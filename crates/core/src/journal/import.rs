//! Read Nomie's file map and its earlier flat events format without executing any add-ons.

use super::patterns::Exclusions;
use super::{
    BTreeMap, BTreeSet, Check, Entry, Journal, Kind, Question, Report, Tracker, readings,
    valid_time,
};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|x| x.is_finite())
}

fn timestamp(v: &Value) -> Option<f64> {
    let ms = if let Some(raw) = number(v) {
        if raw < 1e11 { raw * 1000.0 } else { raw }
    } else {
        let date = OffsetDateTime::parse(v.as_str()?, &Rfc3339).ok()?;
        time::Duration::seconds(date.unix_timestamp())
            .as_seconds_f64()
            .mul_add(1000.0, f64::from(date.millisecond()))
    };
    valid_time(ms).then_some(ms)
}

fn log(row: &Value) -> Option<Entry> {
    let at = timestamp(&row["end"]).or_else(|| timestamp(&row["start"]))?;
    let text = row["note"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| row["notes"].as_str())?
        .to_owned();
    let key = row["_id"].as_str().filter(|s| !s.is_empty());
    let id = key.map_or_else(|| format!("legacy:{at}:{text}"), |id| format!("nomie:{id}"));
    let e = Entry { id, at, text };
    e.check().ok().map(|()| e)
}

fn definition(key: &str, t: &Value, board: String, report: &mut Report) -> Option<Tracker> {
    if !t.is_object() {
        return None;
    }
    let tag = t["tag"]
        .as_str()
        .unwrap_or(key)
        .trim_start_matches('#')
        .to_lowercase();
    let picks: Vec<_> = t["picks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let kind = match t["type"].as_str() {
        Some("tick") | None => Kind::Count,
        Some("note") => Kind::Note,
        Some("value") => Kind::Number,
        Some("timer") => Kind::Timer,
        Some("range") => Kind::Scale,
        Some("picker") if !picks.is_empty() => Kind::Choice,
        _ => {
            report.converted = report.converted.saturating_add(1);
            Kind::Note
        }
    };
    let unit = match t["uom"].as_str() {
        None | Some("num" | "number" | "timer") => String::new(),
        Some(s) => s.to_owned(),
    };
    let started = if kind == Kind::Timer {
        timestamp(&t["started"]).unwrap_or_default()
    } else {
        0.0
    };
    let tracker = Tracker {
        label: t["label"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&tag)
            .to_owned(),
        emoji: t["emoji"].as_str().unwrap_or("🏷️").to_owned(),
        min: number(&t["min"]).unwrap_or(0.0),
        max: number(&t["max"]).unwrap_or(10.0),
        step: number(&t["step"]).filter(|x| *x > 0.0).unwrap_or(1.0),
        mean: t["math"] == "mean",
        tag,
        kind,
        unit,
        started,
        after: Vec::new(),
        picks,
        board,
    };
    tracker.check().ok().map(|()| tracker)
}

#[derive(Default)]
struct Nomie {
    rows: Vec<Value>,
    definitions: BTreeMap<String, Value>,
    boards: BTreeMap<String, String>,
}

impl Nomie {
    fn read(data: &Value, report: &mut Report) -> Check<Self> {
        let mut source = Self::default();
        if let Some(files) = data["files"].as_object() {
            for (path, v) in files {
                let decoded = v.as_str().and_then(|s| serde_json::from_str(s).ok());
                let file = decoded.as_ref().unwrap_or(v);
                match path
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .trim_end_matches(".json")
                {
                    "trackers" => source.trackers(file)?,
                    "boards" | "uniboards" => source.add_boards(file),
                    name if name.ends_with("_last") => (),
                    _ if path.split('/').any(|part| part == "books") => {
                        if let Some(rows) = file.as_array() {
                            source.rows.extend_from_slice(rows);
                        } else {
                            report.skipped = report.skipped.saturating_add(1);
                        }
                    }
                    _ => (),
                }
            }
        } else if let Some(rows) = data["events"].as_array().or_else(|| data.as_array()) {
            source.rows.clone_from(rows);
            if !data["trackers"].is_null() {
                source.trackers(&data["trackers"])?;
            }
            source.add_boards(&data["boards"]);
        }
        if source.rows.is_empty() && source.definitions.is_empty() {
            return Err("No Nomie books, events or trackers found. Choose a JSON backup.");
        }
        Ok(source)
    }

    fn trackers(&mut self, file: &Value) -> Check<()> {
        for (key, t) in file
            .as_object()
            .ok_or("Cannot read the tracker definitions.")?
        {
            self.definitions.insert(key.to_lowercase(), t.clone());
        }
        Ok(())
    }

    fn add_boards(&mut self, file: &Value) {
        for board in file.as_array().into_iter().flatten() {
            let Some(name) = board["label"].as_str().or_else(|| board["name"].as_str()) else {
                continue;
            };
            for key in ["elements", "trackers"] {
                for item in board[key]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    self.boards
                        .entry(item.trim_start_matches('#').to_lowercase())
                        .or_insert_with(|| name.to_owned());
                }
            }
        }
    }

    fn convert(mut self, report: &mut Report, exclusions: &mut Exclusions) -> Journal {
        let mut trackers = Vec::new();
        let mut entries = Vec::new();
        let log_only = self.definitions.is_empty();
        for (key, t) in &self.definitions {
            let board = self
                .boards
                .remove(key)
                .unwrap_or_else(|| "Nomie".to_owned());
            if let Some(tracker) = definition(key, t, board, report) {
                if let Some(include) = t["include"].as_str() {
                    exclusions.automatic.insert(
                        tracker.tag.clone(),
                        readings(include).map(|(tag, _)| tag).collect(),
                    );
                }
                if t["type"] == "note"
                    && t["note"]
                        .as_str()
                        .is_some_and(|s| readings(s).next().is_some())
                {
                    exclusions.templates.insert(tracker.tag.clone());
                }
                trackers.push(tracker);
            } else {
                report.skipped = report.skipped.saturating_add(1);
            }
        }
        for def in self.definitions.values().filter(|t| t["type"] == "note") {
            if let Some(template) = def["note"].as_str() {
                attach_survey(&mut trackers, template);
            }
        }
        for row in self.rows {
            if let Some(e) = log(&row) {
                entries.push(e);
            } else {
                report.skipped = report.skipped.saturating_add(1);
            }
        }
        // Earlier log-only exports have no definitions. A plain numeric tile accepts
        // both bare tags and amounts without guessing what unit the author meant.
        if log_only {
            let tags: BTreeSet<_> = entries
                .iter()
                .flat_map(|e| readings(&e.text).map(|(name, _)| name))
                .collect();
            for tag in tags {
                let board = self
                    .boards
                    .remove(&tag)
                    .unwrap_or_else(|| "Nomie".to_owned());
                if let Some(tile) =
                    definition(&tag, &serde_json::json!({"type":"value"}), board, report)
                {
                    trackers.push(tile);
                }
            }
        }
        Journal {
            tymeit: 1,
            trackers,
            entries,
        }
    }
}

// A Nomie combination tracker lists its fields as tags in a note template.
// With several timers there is no way to know which stop should ask.
fn attach_survey(trackers: &mut [Tracker], template: &str) {
    let mut seen = BTreeSet::new();
    let mut timer = None;
    let mut questions = Vec::new();
    for (tag, _) in readings(template) {
        if !seen.insert(tag.clone()) {
            continue;
        }
        let Some(field) = trackers.iter().find(|t| t.tag == tag) else {
            continue;
        };
        if field.kind == Kind::Timer {
            if timer.replace(tag).is_some() {
                return;
            }
        } else {
            questions.push(Question {
                tag,
                prompt: String::new(),
            });
        }
    }
    if let Some(tag) = timer
        && let Some(t) = trackers.iter_mut().find(|t| t.tag == tag)
    {
        for q in questions {
            if !t.after.iter().any(|old| old.tag == q.tag) {
                t.after.push(q);
            }
        }
    }
}

impl Journal {
    pub(super) fn merge(&mut self, file: &str) -> Check<Report> {
        let file = file.trim_start_matches('\u{feff}');
        let data: Value = serde_json::from_str(file)
            .map_err(|_error| "Cannot read this JSON. Try exporting the backup again.")?;
        let mut report = Report::default();
        let mut exclusions = Exclusions::default();
        let other = if data.get("tymeit").is_some() {
            Self::read(file)?
        } else {
            Nomie::read(&data, &mut report)?.convert(&mut report, &mut exclusions)
        };
        if other.trackers.is_empty() && other.entries.is_empty() {
            return Err("No valid notes or trackers found.");
        }
        let mut ids: BTreeSet<_> = self.entries.iter().map(|e| e.id.clone()).collect();
        let mut imported = BTreeSet::new();
        for e in other.entries {
            imported.insert(e.id.clone());
            if ids.insert(e.id.clone()) {
                self.entries.push(e);
                report.added = report.added.saturating_add(1);
            } else {
                report.duplicates = report.duplicates.saturating_add(1);
            }
        }
        let local_timers: BTreeSet<_> = self
            .trackers
            .iter()
            .filter(|t| t.kind == Kind::Timer)
            .map(|t| t.tag.clone())
            .collect();
        for mut t in other.trackers {
            if self.tracker(&t.tag).is_ok() {
                report.duplicates = report.duplicates.saturating_add(1);
            } else {
                t.after.retain(|q| !local_timers.contains(&q.tag));
                if !t.after.is_empty() {
                    report.surveys.push(t.tag.clone());
                }
                self.trackers.push(t);
                report.trackers = report.trackers.saturating_add(1);
            }
        }
        report.suggestions = self.suggestions(&imported, &exclusions);
        Ok(report)
    }
}
