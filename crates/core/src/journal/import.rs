//! Read Nomie's file map and its earlier flat events format without executing any add-ons.

use super::patterns::Exclusions;
use super::{
    BTreeMap, BTreeSet, Check, Entry, Journal, Kind, Question, Report, Tracker, readings,
    valid_time,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Serialize, Deserialize)]
pub(super) struct Source {
    original: String,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(super) placeholders: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    fields: BTreeMap<String, Value>,
}

fn count(progress: &dyn Fn(String, u32, u32), label: &str, index: usize, total: usize) {
    progress(
        label.to_owned(),
        u32::try_from(index).unwrap_or(u32::MAX),
        u32::try_from(total).unwrap_or(u32::MAX),
    );
}

fn placed(row: &Value) -> bool {
    matches!((number(&row["lat"]),number(&row["lng"])),(Some(lat),Some(lng)) if (lat!=0.0 || lng!=0.0) && lat.abs()<=90.0 && lng.abs()<=180.0)
}

fn fingerprint(e: &Entry) -> String {
    let mut hash = Sha256::new();
    hash.update(e.at.to_bits().to_be_bytes());
    hash.update(e.text.as_bytes());
    hex::encode(hash.finalize())
}

impl Source {
    fn read(e: &Entry, row: &Value, surveys: &BTreeMap<String, BTreeSet<String>>) -> Self {
        let mut placeholders = BTreeSet::new();
        for (tag, _) in readings(&e.text) {
            if let Some(timers) = surveys.get(&tag) {
                for (name, value) in readings(&e.text) {
                    if timers.contains(&name) && value == Some("1") {
                        placeholders.insert(name);
                    }
                }
            }
        }
        let fields = [
            "lat", "lng", "location", "offset", "start", "score", "modified", "source", "pinned",
        ]
        .into_iter()
        .filter_map(|key| {
            row.get(key)
                .filter(|v| !v.is_null())
                .map(|v| (key.to_owned(), v.clone()))
        })
        .collect();
        Self {
            original: fingerprint(e),
            placeholders,
            fields,
        }
    }

    // An edit changes the displayed text, never the identity of the source row.
    fn identify(&self, e: &mut Entry, incoming: &super::Sources, existing: &super::Sources) {
        if !e.id.starts_with("nomie:") {
            return;
        }
        let variant = format!("variant:{}:{}", self.original, e.id);
        if existing.contains_key(&variant)
            || existing
                .get(&e.id)
                .or_else(|| incoming.get(&e.id))
                .is_some_and(|s| s.original != self.original)
        {
            e.id = variant;
        }
    }
}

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

fn log(row: &Value, report: &mut Report) -> Option<Entry> {
    let Some(at) = timestamp(&row["end"]).or_else(|| timestamp(&row["start"])) else {
        report.undated = report.undated.saturating_add(1);
        return None;
    };
    let text = [&row["note"], &row["notes"]]
        .into_iter()
        .filter_map(Value::as_str)
        .find(|s| !s.trim().is_empty());
    let text = if placed(row) {
        report.locations = report.locations.saturating_add(1);
        text.or_else(|| row["location"].as_str().filter(|s| !s.trim().is_empty()))
            .unwrap_or("Location")
    } else if let Some(text) = text {
        text
    } else {
        report.empty = report.empty.saturating_add(1);
        return None;
    }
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
    let mut tracker = Tracker {
        preset: None,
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
    tracker.preset = number(&t["default"]).filter(|n| tracker.on_scale(*n));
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
                    _ if file.as_array().is_some_and(|rows| {
                        rows.iter().any(|r| {
                            (r.get("note").is_some() || r.get("notes").is_some())
                                && (r.get("end").is_some() || r.get("start").is_some())
                        })
                    }) =>
                    {
                        if let Some(rows) = file.as_array() {
                            source.rows.extend_from_slice(rows);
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
        } else if data.get("events").is_none() && data["trackers"].is_object() {
            source.trackers(&data["trackers"])?;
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

    fn survey_timers(&self, trackers: &[Tracker]) -> BTreeMap<String, BTreeSet<String>> {
        let timers: BTreeSet<_> = trackers
            .iter()
            .filter(|t| t.kind == Kind::Timer)
            .map(|t| &t.tag)
            .collect();
        self.definitions
            .iter()
            .filter(|(_, t)| t["type"] == "note")
            .filter_map(|(key, t)| {
                let template = t["note"].as_str()?;
                let tag = t["tag"]
                    .as_str()
                    .unwrap_or(key)
                    .trim_start_matches('#')
                    .to_lowercase();
                Some((
                    tag,
                    readings(template)
                        .map(|(tag, _)| tag)
                        .filter(|name| timers.contains(name))
                        .collect(),
                ))
            })
            .collect()
    }

    fn convert(
        mut self,
        existing: &super::Sources,
        report: &mut Report,
        exclusions: &mut Exclusions,
        progress: &dyn Fn(String, u32, u32),
    ) -> Journal {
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
        for (key, def) in self.definitions.iter().filter(|(_, t)| t["type"] == "note") {
            if let Some(template) = def["note"].as_str() {
                let tag = def["tag"]
                    .as_str()
                    .unwrap_or(key)
                    .trim_start_matches('#')
                    .to_lowercase();
                attach_survey(&mut trackers, &tag, template);
            }
        }
        let surveys = self.survey_timers(&trackers);
        let mut sources = BTreeMap::new();
        let total = self.rows.len();
        for (index, row) in self.rows.into_iter().enumerate() {
            if index.is_multiple_of(500) {
                count(progress, "Reading Nomie records", index, total);
            }
            if let Some(mut e) = log(&row, report) {
                let source = Source::read(&e, &row, &surveys);
                source.identify(&mut e, &sources, existing);
                sources.entry(e.id.clone()).or_insert(source);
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
            sources,
            trackers,
            entries,
        }
    }
}

// A Nomie combination tracker lists its fields as tags in a note template.
// With several timers there is no way to know which stop should ask.
fn attach_survey(trackers: &mut [Tracker], owner: &str, template: &str) {
    let mut seen = BTreeSet::new();
    let mut timers = Vec::new();
    let mut questions = Vec::new();
    for (tag, _) in readings(template) {
        if tag == owner || !seen.insert(tag.clone()) {
            continue;
        }
        let Some(field) = trackers.iter().find(|t| t.tag == tag) else {
            continue;
        };
        if field.kind == Kind::Timer {
            timers.push(tag);
        } else {
            questions.push(Question {
                tag,
                prompt: String::new(),
            });
        }
    }
    if questions.len() >= 2
        && let Some(note) = trackers
            .iter_mut()
            .find(|t| t.tag == owner && t.kind == Kind::Note)
    {
        note.after.clone_from(&questions);
    }
    if let [tag] = timers.as_slice()
        && let Some(t) = trackers.iter_mut().find(|t| &t.tag == tag)
    {
        for q in questions {
            if !t.after.iter().any(|old| old.tag == q.tag) {
                t.after.push(q);
            }
        }
    }
}

impl Journal {
    fn check_imported_values(&self, ids: &BTreeSet<String>, report: &mut Report) {
        let trackers: BTreeMap<_, _> = self.trackers.iter().map(|t| (&t.tag, t)).collect();
        for e in self.entries.iter().filter(|e| ids.contains(&e.id)) {
            if let Some(source) = self.sources.get(&e.id) {
                for _ in &source.placeholders {
                    report.placeholders = report.placeholders.saturating_add(1);
                }
            }
            for (tag, value) in super::interpreted(e, &self.sources) {
                if value.is_some()
                    && trackers
                        .get(&tag)
                        .is_none_or(|t| super::measurement(t, value).is_none())
                {
                    report.unparsed = report.unparsed.saturating_add(1);
                }
            }
        }
    }

    pub(super) fn merge(
        &mut self,
        file: &str,
        progress: &dyn Fn(String, u32, u32),
    ) -> Check<Report> {
        let file = file.trim_start_matches('\u{feff}');
        progress("Parsing backup…".into(), 0, 0);
        let data: Value = serde_json::from_str(file)
            .map_err(|_error| "Cannot read this JSON. Try exporting the backup again.")?;
        let mut report = Report::default();
        let mut exclusions = Exclusions::default();
        let mut other = if data.get("tymeit").is_some() {
            drop(data);
            Self::read(file)?
        } else {
            report.nomie = true;
            let nomie = Nomie::read(&data, &mut report)?;
            drop(data);
            nomie.convert(&self.sources, &mut report, &mut exclusions, progress)
        };
        if other.trackers.is_empty() && other.entries.is_empty() {
            return Err("No valid notes or trackers found.");
        }
        let mut ids: BTreeMap<_, _> = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.id.clone(), i))
            .collect();
        let mut imported = BTreeSet::new();
        // Identify reused Nomie IDs in the original file order before prioritizing recent notes.
        other.entries.sort_by(|a, b| b.at.total_cmp(&a.at));
        let total = other.entries.len();
        for (index, e) in other.entries.into_iter().enumerate() {
            if index.is_multiple_of(500) {
                count(progress, "Merging newest first", index, total);
            }
            imported.insert(e.id.clone());
            if let Some(old) = ids.get(&e.id).and_then(|i| self.entries.get(*i)) {
                if old.text == e.text && old.at.to_bits() == e.at.to_bits() {
                    report.duplicates = report.duplicates.saturating_add(1);
                } else {
                    report.conflicts = report.conflicts.saturating_add(1);
                }
                continue;
            }
            if e.id.starts_with("variant:") {
                report.variants = report.variants.saturating_add(1);
            }
            if let Some(source) = other.sources.remove(&e.id) {
                self.sources.insert(e.id.clone(), source);
            }
            ids.insert(e.id.clone(), self.entries.len());
            self.entries.push(e);
            report.added = report.added.saturating_add(1);
        }
        let local_timers: BTreeSet<_> = self
            .trackers
            .iter()
            .filter(|t| t.kind == Kind::Timer)
            .map(|t| t.tag.clone())
            .collect();
        for mut t in other.trackers {
            t.after.retain(|q| !local_timers.contains(&q.tag));
            if let Ok(local) = self.tracker(&t.tag) {
                if local.preset.is_none()
                    && let Some(value) = t.preset.filter(|n| local.on_scale(*n))
                {
                    local.preset = Some(value);
                    report.defaults.push(t.tag.clone());
                }
                // Early imports saved the note tile without its template.
                if report.nomie
                    && t.kind == Kind::Note
                    && local.kind == Kind::Note
                    && local.after.is_empty()
                    && !t.after.is_empty()
                {
                    local.after = t.after;
                    report.forms.push(t.tag.clone());
                }
                report.retained.push(t.tag);
            } else {
                if t.started != 0.0 {
                    report.running.push(t.tag.clone());
                }
                if !t.after.is_empty() {
                    if t.kind == Kind::Note {
                        report.forms.push(t.tag.clone());
                    } else {
                        report.surveys.push(t.tag.clone());
                    }
                }
                self.trackers.push(t);
                report.trackers = report.trackers.saturating_add(1);
            }
        }
        progress(
            format!("Checking measurements · {total} entries processed"),
            0,
            0,
        );
        self.check_imported_values(&imported, &mut report);
        progress("Finding recurring timer questions…".into(), 0, 0);
        report.suggestions = self.suggestions(&imported, &exclusions);
        Ok(report)
    }
}
