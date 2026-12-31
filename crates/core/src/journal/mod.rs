//! The persisted journal is also the portable backup. Derived totals never go on disk.

mod import;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
/// A single request against a saved journal. All timestamps are epoch milliseconds.
#[serde(tag = "type")]
pub enum Action {
    /// Read the selected week.
    Open,
    /// Merge a backup into a copy.
    Import {
        /// Original file text.
        file: String,
    },
    /// Add a note.
    Add(Entry),
    /// Correct a note without changing its identity.
    Edit(Entry),
    /// Remove a note.
    Delete {
        /// Note identifier.
        id: String,
    },
    /// Create a tag.
    Create(Tracker),
    /// Update settings under the same tag.
    Update(Tracker),
    /// Remove a tile, leaving notes untouched.
    Remove {
        /// Tracker name.
        tag: String,
    },
    /// Start or finish timing.
    Timer {
        /// Timer name.
        tag: String,
        /// Time of tap.
        at: f64,
        /// Identity of the resulting note.
        id: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Entry {
    id: String,
    at: f64,
    text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[derive(PartialEq, Eq)]
enum Kind {
    Count,
    Number,
    Scale,
    Timer,
    Choice,
    Note,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Tracker {
    tag: String,
    label: String,
    emoji: String,
    kind: Kind,
    unit: String,
    min: f64,
    max: f64,
    step: f64,
    picks: Vec<String>,
    board: String,
    mean: bool,
    started: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Series {
    tracker: Tracker,
    days: Vec<f64>,
    counts: Vec<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[derive(Default)]
pub struct Report {
    added: u32,
    trackers: u32,
    duplicates: u32,
    skipped: u32,
    converted: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Span {
    id: String,
    tag: String,
    start: f64,
    end: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
/// The complete candidate state or an error with no state to commit.
#[serde(tag = "status")]
pub enum JournalView {
    /// Ready for display.
    Ready {
        /// Portable backup.
        saved: String,
        /// Latest first.
        entries: Vec<Entry>,
        /// Board and its daily statistics.
        series: Vec<Series>,
        /// Timer intervals derived from completed entries.
        spans: Vec<Span>,
        /// Import counts.
        report: Report,
    },
    /// The existing journal should remain unchanged.
    Error {
        /// Safe to show to the user.
        message: String,
    },
}

#[derive(Serialize, Deserialize)]
struct Journal {
    tymeit: u8,
    trackers: Vec<Tracker>,
    entries: Vec<Entry>,
}

type Check<T> = Result<T, &'static str>;

fn valid_time(at: f64) -> bool {
    (1.0..=253_402_300_799_999.0).contains(&at)
}

fn tag_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-')
}

impl Tracker {
    fn check(&self) -> Check<()> {
        if self.tag.is_empty()
            || !self.tag.chars().all(tag_char)
            || self.tag != self.tag.to_lowercase()
            || self.label.trim().is_empty()
        {
            return Err(
                "Give the tracker a name and a lowercase tag using letters, digits, _ or -.",
            );
        }
        if self.kind == Kind::Scale && (self.min >= self.max || self.step <= 0.0) {
            return Err("Check the limits and step of your scale.");
        }
        if self.kind == Kind::Choice && self.picks.iter().all(|s| s.trim().is_empty()) {
            return Err("Enter at least one choice.");
        }
        if self.started != 0.0 && (self.kind != Kind::Timer || !valid_time(self.started)) {
            return Err("Invalid timer start.");
        }
        Ok(())
    }
}

impl Entry {
    fn check(&self) -> Check<()> {
        if self.id.is_empty() || self.text.trim().is_empty() || !valid_time(self.at) {
            return Err("Enter a note and a valid date.");
        }
        Ok(())
    }
}

impl Journal {
    fn read(saved: &str) -> Check<Self> {
        let data: Self = serde_json::from_str(saved)
            .map_err(|_error| "Cannot read the Tymeit journal. Nothing has been changed.")?;
        if data.tymeit != 1 {
            return Err("Unsupported Tymeit backup version.");
        }
        let mut tags = BTreeSet::new();
        for t in &data.trackers {
            t.check()?;
            if !tags.insert(&t.tag) {
                return Err("Duplicate tracker in journal.");
            }
        }
        let mut ids = BTreeSet::new();
        for e in &data.entries {
            e.check()?;
            if !ids.insert(&e.id) {
                return Err("Duplicate note in journal.");
            }
        }
        Ok(data)
    }

    fn tracker(&mut self, tag: &str) -> Check<&mut Tracker> {
        self.trackers
            .iter_mut()
            .find(|t| t.tag == tag)
            .ok_or("Tracker not found.")
    }

    fn add(&mut self, entry: Entry) -> Check<()> {
        entry.check()?;
        if self.entries.iter().any(|e| e.id == entry.id) {
            return Err("This entry already exists.");
        }
        self.entries.push(entry);
        Ok(())
    }

    fn timer(&mut self, tag: &str, at: f64, id: String) -> Check<()> {
        let t = self.tracker(tag)?;
        if t.kind != Kind::Timer || !valid_time(at) {
            return Err("Invalid timer.");
        }
        if t.started == 0.0 {
            t.started = at;
            return Ok(());
        }
        if at < t.started {
            return Err("Stop time precedes the start.");
        }
        let seconds = (at - t.started) / 1000.0;
        t.started = 0.0;
        self.add(Entry {
            id,
            at,
            text: format!("#{tag}({seconds})"),
        })
    }

    fn apply(&mut self, action: Action) -> Check<Report> {
        match action {
            Action::Open => (),
            Action::Import { file } => return self.merge(&file),
            Action::Add(e) => self.add(e)?,
            Action::Edit(e) => {
                e.check()?;
                let old = self
                    .entries
                    .iter_mut()
                    .find(|old| old.id == e.id)
                    .ok_or("Entry not found.")?;
                *old = e;
            }
            Action::Delete { id } => self.entries.retain(|e| e.id != id),
            Action::Create(t) => {
                t.check()?;
                if self.tracker(&t.tag).is_ok() {
                    return Err("That tag is already in use.");
                }
                self.trackers.push(t);
            }
            Action::Update(t) => {
                t.check()?;
                let old = self.tracker(&t.tag)?;
                if old.started != 0.0 {
                    return Err("Stop this timer before editing it.");
                }
                *old = t;
            }
            Action::Remove { tag } => {
                if self.tracker(&tag)?.started != 0.0 {
                    return Err("Stop this timer before removing it.");
                }
                self.trackers.retain(|t| t.tag != tag);
            }
            Action::Timer { tag, at, id } => self.timer(&tag, at, id)?,
        }
        Ok(Report::default())
    }
}

fn readings(note: &str) -> impl Iterator<Item = (String, Option<&str>)> {
    note.split('#').skip(1).filter_map(|s| {
        let tag = s.split(|c| !tag_char(c)).next()?;
        if tag.is_empty() {
            return None;
        }
        let value = match s.strip_prefix(tag)?.strip_prefix('(') {
            Some(rest) => Some(rest.split_once(')')?.0.trim()),
            None => None,
        };
        Some((tag.to_lowercase(), value))
    })
}

fn seconds(text: &str) -> Option<f64> {
    let mut parts = text.split(':');
    let first = parts.next()?.parse::<f64>().ok()?;
    let elapsed = if let Some(minutes) = parts.next() {
        let m = minutes.parse::<f64>().ok()?;
        let s = parts.next().unwrap_or("0").parse::<f64>().ok()?;
        if parts.next().is_some() || !(0.0..60.0).contains(&m) || !(0.0..60.0).contains(&s) {
            return None;
        }
        first.mul_add(3600.0, m.mul_add(60.0, s))
    } else {
        first
    };
    (elapsed.is_finite() && elapsed >= 0.0).then_some(elapsed)
}

fn spans(entries: &[Entry], trackers: &[Tracker]) -> Vec<Span> {
    let timers: BTreeSet<_> = trackers
        .iter()
        .filter(|t| t.kind == Kind::Timer)
        .map(|t| &t.tag)
        .collect();
    let mut result = Vec::new();
    for e in entries {
        for (tag, value) in readings(&e.text) {
            if timers.contains(&tag)
                && let Some(elapsed) = value.and_then(seconds)
            {
                let start = elapsed.mul_add(-1000.0, e.at).round();
                if valid_time(start) {
                    result.push(Span {
                        id: e.id.clone(),
                        tag,
                        start,
                        end: e.at,
                    });
                }
            }
        }
    }
    result
}

fn measurement(kind: &Kind, text: Option<&str>) -> Option<f64> {
    match kind {
        Kind::Timer => seconds(text?),
        Kind::Choice | Kind::Note => Some(1.0),
        Kind::Count | Kind::Number | Kind::Scale => text
            .unwrap_or("1")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite()),
    }
}

fn totals(entries: &[Entry], trackers: Vec<Tracker>, days: &[f64]) -> Vec<Series> {
    let n = days.len().saturating_sub(1);
    let mut series: Vec<_> = trackers
        .into_iter()
        .map(|tracker| Series {
            tracker,
            days: vec![0.0; n],
            counts: vec![0; n],
        })
        .collect();
    let mut by_tag: BTreeMap<_, _> = series
        .iter_mut()
        .map(|s| (s.tracker.tag.clone(), s))
        .collect();
    for e in entries {
        let Some(day) = days
            .windows(2)
            .position(|bounds| matches!(bounds,[start,end] if *start<=e.at && e.at<*end))
        else {
            continue;
        };
        for (tag, value) in readings(&e.text) {
            if let Some(series) = by_tag.get_mut(&tag)
                && let Some(value) = measurement(&series.tracker.kind, value)
                && let Some(total) = series.days.get_mut(day)
                && let Some(count) = series.counts.get_mut(day)
            {
                *count = count.saturating_add(1);
                if (*total + value).is_finite() {
                    *total += value;
                }
            }
        }
    }
    for s in &mut series {
        if s.tracker.mean {
            for (total, count) in s.days.iter_mut().zip(&s.counts) {
                *total /= f64::from((*count).max(1));
            }
        }
    }
    series
}

fn run(saved: &str, action: Action, days: &[f64]) -> Check<JournalView> {
    let mut data = Journal::read(if saved.is_empty() {
        include_str!("starter.json")
    } else {
        saved
    })?;
    if saved.is_empty() && matches!(action, Action::Import { .. }) {
        data.trackers.clear();
    }
    let report = data.apply(action)?;
    data.entries.sort_by(|a, b| b.at.total_cmp(&a.at));
    let saved = serde_json::to_string(&data).map_err(|_error| "Could not prepare a backup.")?;
    let spans = spans(&data.entries, &data.trackers);
    let series = totals(&data.entries, data.trackers, days);
    Ok(JournalView::Ready {
        saved,
        entries: data.entries,
        series,
        spans,
        report,
    })
}

/// Calculate a journal revision. Supply consecutive local midnights to account for daylight saving.
#[must_use]
pub fn journal(saved: &str, action: Action, days: impl AsRef<[f64]>) -> JournalView {
    run(saved, action, days.as_ref()).unwrap_or_else(|message| JournalView::Error {
        message: message.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn request(saved: &str, action: Value) -> Value {
        let view = journal(
            saved,
            serde_json::from_value(action).unwrap(),
            [1.0, 1_700_000_000_000.0, 1_800_000_000_000.0],
        );
        let result = serde_json::to_value(view).unwrap();
        assert_eq!(result["status"], "Ready", "{result}");
        result
    }
    fn saved(v: &Value) -> &str {
        v["saved"].as_str().unwrap()
    }

    #[test]
    fn repeated_books_keep_the_local_edit() {
        let rows =
            json!([{"_id":"a","note":"Lunch #water(2) @sam +work","end":1_700_000_000_000_u64}]);
        let backup = json!({"type":"Import","file":json!({"version":"6.0","files":{
            "data/books/2023-11-1": rows, "data/books/2023-11-2":rows.to_string(),
            "trackers.json":{"water":{"type":"value","uom":"glasses"}},
            "boards.json":[{"label":"Health","elements":["#water"]}],
            "books/bad":[{"note":"no date"}]
        }}).to_string()});
        let first = request("", backup.clone());
        assert_eq!(first["series"][0]["days"], json!([0.0, 2.0]));
        assert_eq!(first["series"][0]["tracker"]["board"], "Health");
        assert_eq!(first["report"]["skipped"], 1);
        assert_eq!(first["report"]["duplicates"], 1);
        let edit = request(
            saved(&first),
            json!({"type":"Edit","id":"nomie:a","text":"#water(3) #water(1)","at":1_700_000_000_000_u64}),
        );
        let again = request(saved(&edit), backup);
        assert_eq!(saved(&edit), saved(&again));
        assert_eq!(again["series"][0]["days"], json!([0.0, 4.0]));
        let restored = request("", json!({"type":"Import","file":saved(&again)}));
        assert_eq!(saved(&restored), saved(&again));
    }

    #[test]
    fn timing_survives_a_reload() {
        let start = request("", json!({"type":"Timer","tag":"focus","at":1000,"id":"a"}));
        let open = request(saved(&start), json!({"type":"Open"}));
        let end = request(
            saved(&open),
            json!({"type":"Timer","tag":"focus","at":601_000,"id":"b"}),
        );
        assert_eq!(end["entries"][0]["text"], "#focus(600)");
        assert_eq!(end["spans"][0]["start"], 1000.0);
        assert_eq!(end["spans"][0]["end"], 601_000.0);
        let removed = request(saved(&end), json!({"type":"Delete","id":"b"}));
        assert_eq!(removed["entries"], json!([]));
    }

    #[test]
    fn logs_without_definitions_keep_numeric_tags() {
        let rows = json!([{"start":1_700_000_001,"notes":"#tea #tea(1.5) +home @amy"}]);
        let result = request("", json!({"type":"Import","file":rows.to_string()}));
        assert_eq!(result["series"][0]["tracker"]["tag"], "tea");
        assert_eq!(result["series"][0]["days"], json!([0.0, 2.5]));
        let again = request(
            saved(&result),
            json!({"type":"Import","file":rows.to_string()}),
        );
        assert_eq!(saved(&result), saved(&again));
    }

    #[test]
    fn rejects_damaged_and_unknown_backups() {
        for file in ["{", "{}", "{\"tymeit\":2}", "{\"events\":[null]}"] {
            assert!(matches!(
                journal(
                    "",
                    Action::Import {
                        file: file.to_owned()
                    },
                    []
                ),
                JournalView::Error { .. }
            ));
        }
    }
}
