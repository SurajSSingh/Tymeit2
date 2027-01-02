//! Suggestions are evidence from a single backup. Only accepted links are persisted.

use super::{
    BTreeMap, BTreeSet, Check, Deserialize, Entry, Journal, Kind, Question, Serialize, Sources,
    Tracker, interpreted, seconds,
};

const WINDOW_MS: f64 = 180_000.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct QuestionLink {
    timer: String,
    tag: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub(super) struct Suggestion {
    link: QuestionLink,
    together: u32,
    stops: u32,
}

#[derive(Default)]
pub(super) struct Exclusions {
    pub(super) templates: BTreeSet<String>,
    pub(super) automatic: BTreeMap<String, BTreeSet<String>>,
}

struct Stop<'a> {
    at: f64,
    // Ambiguous timer entries also block a nearby note from matching another stop.
    timer: Option<&'a Tracker>,
    fields: BTreeSet<&'a str>,
}

#[derive(Default)]
struct History<'a> {
    stops: Vec<Stop<'a>>,
    notes: Vec<(f64, BTreeSet<&'a str>)>,
}

impl<'a> History<'a> {
    fn record(
        &mut self,
        entry: &Entry,
        sources: &Sources,
        trackers: &BTreeMap<&str, &'a Tracker>,
        exclusions: &Exclusions,
    ) {
        let mut fields = BTreeSet::new();
        let mut timers = Vec::new();
        for (tag, value) in interpreted(entry, sources) {
            let Some(&tracker) = trackers.get(tag.as_str()) else {
                continue;
            };
            if tracker.kind == Kind::Timer {
                timers.push(value.and_then(seconds).map(|_| tracker));
            } else if !exclusions.templates.contains(&tag) {
                fields.insert(tracker.tag.as_str());
            }
        }
        match timers.as_slice() {
            [] if !fields.is_empty() => self.notes.push((entry.at, fields)),
            [] => (),
            _ => self.stops.push(Stop {
                at: entry.at,
                timer: match timers.as_slice() {
                    [only] => *only,
                    _ => None,
                },
                fields,
            }),
        }
    }

    fn collect(mut self, exclusions: &Exclusions) -> Vec<Suggestion> {
        self.stops.sort_by(|a, b| a.at.total_cmp(&b.at));
        for (at, fields) in self.notes {
            let start = self.stops.partition_point(|s| s.at < at - WINDOW_MS);
            let end = self.stops.partition_point(|s| s.at <= at);
            if let Some([stop]) = self.stops.get_mut(start..end) {
                stop.fields.extend(fields);
            }
        }
        let mut counts = BTreeMap::<_, (u32, BTreeMap<_, u32>)>::new();
        for stop in self.stops {
            let Some(timer) = stop.timer.filter(|t| t.started == 0.0) else {
                continue;
            };
            let (total, by_field) = counts.entry(timer.tag.as_str()).or_default();
            *total = total.saturating_add(1);
            for field in stop.fields {
                if timer.after.iter().any(|q| q.tag == field)
                    || exclusions.includes(&timer.tag, field)
                    || exclusions.includes(field, &timer.tag)
                {
                    continue;
                }
                let count = by_field.entry(field).or_default();
                *count = count.saturating_add(1);
            }
        }
        let mut result = Vec::new();
        for (timer, (stops, by_field)) in counts {
            for (tag, together) in by_field {
                if together >= 2 {
                    result.push(Suggestion {
                        link: QuestionLink {
                            timer: timer.to_owned(),
                            tag: tag.to_owned(),
                        },
                        together,
                        stops,
                    });
                }
            }
        }
        result
    }
}

impl Exclusions {
    fn includes(&self, source: &str, target: &str) -> bool {
        self.automatic
            .get(source)
            .is_some_and(|tags| tags.contains(target))
    }
}

impl Journal {
    pub(super) fn suggestions(
        &self,
        imported: &BTreeSet<String>,
        exclusions: &Exclusions,
    ) -> Vec<Suggestion> {
        let trackers = self.trackers.iter().map(|t| (t.tag.as_str(), t)).collect();
        let mut history = History::default();
        for entry in &self.entries {
            if imported.contains(&entry.id) {
                history.record(entry, &self.sources, &trackers, exclusions);
            }
        }
        history.collect(exclusions)
    }

    pub(super) fn link_questions(&mut self, links: Vec<QuestionLink>) -> Check<()> {
        for link in links {
            let timer = self.tracker(&link.timer)?;
            if timer.started != 0.0 {
                return Err("Stop this timer before editing it.");
            }
            timer.after.push(Question {
                tag: link.tag,
                prompt: String::new(),
            });
        }
        Ok(())
    }
}
