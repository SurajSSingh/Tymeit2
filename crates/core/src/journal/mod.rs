//! The persisted journal is also the portable backup. Derived totals never go on disk.

mod followups;
mod import;
mod patterns;
mod values;
mod window;

use followups::{Answer, Question, TimerEvent};
use patterns::{QuestionLink, Suggestion};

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
    /// Append selected links to the import candidate in a single revision.
    LinkQuestions {
        /// Timer and tracker pairs chosen in the preview.
        links: Vec<QuestionLink>,
        /// Incoming timer starts declined in the preview.
        #[serde(default)]
        dismiss: Vec<String>,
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
    /// Offer the starter questions in an existing journal.
    SetupTimers,
    /// Append answers to a completed timer entry.
    Answer {
        /// The timer that was stopped.
        tag: String,
        /// The stop entry.
        id: String,
        /// Only fields the person filled in.
        answers: Vec<Answer>,
    },
    /// Log a group of explicit answers in a single entry.
    Survey {
        /// Note tracker that owns these fields.
        tag: String,
        /// New entry identifier.
        id: String,
        /// Time of the check-in.
        at: f64,
        /// Only fields the person filled in.
        answers: Vec<Answer>,
    },
    /// Abandon the running session without writing a note.
    DiscardTimer {
        /// Timer to discard.
        tag: String,
        /// Protect a subsequent start from an outdated confirmation.
        started: f64,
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
#[derive(Copy, PartialEq, Eq)]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    preset: Option<f64>,
    picks: Vec<String>,
    board: String,
    mean: bool,
    started: f64,
    #[serde(default)]
    after: Vec<Question>,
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
    variants: u32,
    conflicts: u32,
    unparsed: u32,
    placeholders: u32,
    locations: u32,
    undated: u32,
    empty: u32,
    retained: Vec<String>,
    running: Vec<String>,
    nomie: bool,
    surveys: Vec<String>,
    forms: Vec<String>,
    defaults: Vec<String>,
    suggestions: Vec<Suggestion>,
    questions: Vec<Question>,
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
        /// Optional smaller working copy with the selected week and all later notes.
        active: String,
        /// Older notes and source metadata omitted from the working copy.
        history: String,
        /// Latest first.
        entries: Vec<Entry>,
        /// Board and its daily statistics.
        series: Vec<Series>,
        /// Timer intervals derived from completed entries.
        spans: Vec<Span>,
        /// Import details and questions triggered by this action.
        report: Box<Report>,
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
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    sources: BTreeMap<String, import::Source>,
}

type Check<T> = Result<T, &'static str>;

fn valid_time(at: f64) -> bool {
    (1.0..=253_402_300_799_999.0).contains(&at)
}

fn tag_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-')
}

impl Tracker {
    fn on_scale(&self, n: f64) -> bool {
        let steps = (n - self.min) / self.step;
        self.kind == Kind::Scale
            && (self.min..=self.max).contains(&n)
            && steps.is_finite()
            && (steps - steps.round()).abs() <= 1e-7
    }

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
        if self.preset.is_some_and(|n| !self.on_scale(n)) {
            return Err("Choose a default on the scale.");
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
        let data = Self::unpack(saved)?;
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
        data.check_questions()?;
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

    fn timer(&mut self, tag: &str, at: f64, id: String) -> Check<TimerEvent> {
        let t = self.tracker(tag)?;
        if t.kind != Kind::Timer || !valid_time(at) {
            return Err("Invalid timer.");
        }
        if t.started == 0.0 {
            t.started = at;
            return Ok(TimerEvent::Started);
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
        })?;
        Ok(TimerEvent::Stopped)
    }

    fn apply(&mut self, action: Action, progress: &dyn Fn(String, u32, u32)) -> Check<Report> {
        let mut report = Report::default();
        match action {
            Action::Open => (),
            Action::SetupTimers => return self.setup_timers(),
            Action::Import { file } => return self.merge(&file, progress),
            Action::LinkQuestions { links, dismiss } => {
                for tag in dismiss {
                    let timer = self.tracker(&tag)?;
                    if timer.started == 0.0 {
                        return Err("No running timer to dismiss.");
                    }
                    timer.started = 0.0;
                }
                self.link_questions(links)?;
            }
            Action::Add(e) => self.add(e)?,
            Action::Edit(e) => {
                e.check()?;
                let old = self
                    .entries
                    .iter_mut()
                    .find(|old| old.id == e.id)
                    .ok_or("Entry not found.")?;
                if old.text != e.text
                    && let Some(source) = self.sources.get_mut(&e.id)
                {
                    source.placeholders.clear();
                }
                *old = e;
            }
            Action::Delete { id } => {
                self.sources.remove(&id);
                self.entries.retain(|e| e.id != id);
            }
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
                let unlink =
                    (old.kind != Kind::Timer && t.kind == Kind::Timer).then(|| t.tag.clone());
                *old = t;
                if let Some(tag) = unlink {
                    self.unlink(&tag);
                }
            }
            Action::Remove { tag } => {
                if self.tracker(&tag)?.started != 0.0 {
                    return Err("Stop this timer before removing it.");
                }
                self.unlink(&tag);
                self.trackers.retain(|t| t.tag != tag);
            }
            Action::Answer { tag, id, answers } => self.answer(&tag, &id, &answers)?,
            Action::Survey {
                tag,
                id,
                at,
                answers,
            } => {
                let fields = self.responses(&tag, Kind::Note, &answers)?;
                self.add(Entry {
                    id,
                    at,
                    text: format!("#{tag} {fields}"),
                })?;
            }
            Action::DiscardTimer { tag, started } => {
                let timer = self.tracker(&tag)?;
                if timer.kind != Kind::Timer
                    || !valid_time(started)
                    || timer.started.to_bits() != started.to_bits()
                {
                    return Err("This timer is no longer running from that start.");
                }
                timer.started = 0.0;
            }
            Action::Timer { tag, at, id } => {
                let event = self.timer(&tag, at, id)?;
                report.questions = self.tracker(&tag)?.questions_for(event).to_vec();
            }
        }
        Ok(report)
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

type Sources = BTreeMap<String, import::Source>;

fn interpreted<'a>(
    e: &'a Entry,
    sources: &'a Sources,
) -> impl Iterator<Item = (String, Option<&'a str>)> {
    let source = sources.get(&e.id);
    readings(&e.text).filter(move |(tag, value)| {
        !(*value == Some("1") && source.is_some_and(|s| s.placeholders.contains(tag)))
    })
}

fn spans(entries: &[Entry], trackers: &[Tracker], sources: &Sources) -> Vec<Span> {
    let timers: BTreeSet<_> = trackers
        .iter()
        .filter(|t| t.kind == Kind::Timer)
        .map(|t| &t.tag)
        .collect();
    let mut result = Vec::new();
    for e in entries {
        for (tag, value) in interpreted(e, sources) {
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

fn measurement(tracker: &Tracker, text: Option<&str>) -> Option<f64> {
    match tracker.kind {
        Kind::Timer => seconds(text?),
        Kind::Choice | Kind::Note => Some(1.0),
        Kind::Count | Kind::Number | Kind::Scale => {
            values::amount(text.unwrap_or("1"), &tracker.unit)
        }
    }
}

fn totals(
    entries: &[Entry],
    trackers: Vec<Tracker>,
    days: &[f64],
    sources: &Sources,
) -> Vec<Series> {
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
        for (tag, value) in interpreted(e, sources) {
            if let Some(series) = by_tag.get_mut(&tag)
                && let Some(value) = measurement(&series.tracker, value)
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

fn run(
    saved: &str,
    action: Action,
    days: &[f64],
    progress: &dyn Fn(String, u32, u32),
) -> Check<JournalView> {
    let mut data = Journal::read(if saved.is_empty() {
        include_str!("starter.json")
    } else {
        saved
    })?;
    if saved.is_empty() && matches!(action, Action::Import { .. }) {
        data.trackers.clear();
    }
    let report = data.apply(action, progress)?;
    data.check_questions()?;
    data.entries.sort_by(|a, b| b.at.total_cmp(&a.at));
    if report.added > 0 || report.trackers > 0 {
        progress(
            format!("Preparing review · {} entries", data.entries.len()),
            0,
            0,
        );
    }
    let saved = serde_json::to_string(&data).map_err(|_error| "Could not prepare a backup.")?;
    let spans = spans(&data.entries, &data.trackers, &data.sources);
    let series = totals(&data.entries, data.trackers.clone(), days, &data.sources);
    let (entries, active, history) = data.into_parts(days)?;
    Ok(JournalView::Ready {
        saved,
        active,
        history,
        entries,
        series,
        spans,
        report: Box::new(report),
    })
}

/// Prepare a complete preview, reporting phases and counts without any journal text.
#[must_use]
pub fn preview(
    saved: &str,
    file: String,
    days: impl AsRef<[f64]>,
    progress: impl Fn(String, u32, u32),
) -> JournalView {
    progress("Checking the current journal…".into(), 0, 0);
    run(saved, Action::Import { file }, days.as_ref(), &progress).unwrap_or_else(|message| {
        JournalView::Error {
            message: message.to_owned(),
        }
    })
}

/// Calculate a journal revision. Supply consecutive local midnights to account for daylight saving.
#[must_use]
pub fn journal(saved: &str, action: Action, days: impl AsRef<[f64]>) -> JournalView {
    run(saved, action, days.as_ref(), &|_, _, _| {}).unwrap_or_else(|message| JournalView::Error {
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
    fn recovers_valid_defaults_without_overriding_personal_settings() {
        let backup = |value: &str| {
            json!({"type":"Import","file":json!({"trackers":{
            "energy":{"type":"range","min":"-5","max":"5","step":"1","default":value}
        }}).to_string()})
        };
        let old = request("", backup("1.5"));
        assert!(tracker(&old, "energy")["tracker"]["preset"].is_null());
        let restored = request(saved(&old), backup("0"));
        assert_eq!(restored["report"]["defaults"], json!(["energy"]));
        assert_eq!(tracker(&restored, "energy")["tracker"]["preset"], 0.0);
        let repeated = request(saved(&restored), backup("3"));
        assert_eq!(saved(&repeated), saved(&restored));
        assert_eq!(
            saved(&request(
                "",
                json!({"type":"Import","file":saved(&restored)})
            )),
            saved(&restored)
        );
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

    fn stopped(tag: &str) -> Value {
        let start = request("", json!({"type":"Timer","tag":tag,"at":1000,"id":"start"}));
        request(
            saved(&start),
            json!({"type":"Timer","tag":tag,"at":901_000,"id":"stop"}),
        )
    }

    fn tracker<'a>(view: &'a Value, tag: &str) -> &'a Value {
        view["series"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["tracker"]["tag"] == tag)
            .unwrap()
    }

    fn fails(state: &Value, action: Value) {
        assert!(matches!(
            journal(saved(state), serde_json::from_value(action).unwrap(), []),
            JournalView::Error { .. }
        ));
    }

    #[test]
    fn skip_keeps_time_and_answers_do_not_move_the_stop() {
        let meal = stopped("eating");
        let skipped = request(saved(&meal), json!({"type":"Open"}));
        assert_eq!(
            skipped["entries"],
            json!([{"id":"stop","at":901_000.0,"text":"#eating(900)"}])
        );
        assert_eq!(tracker(&skipped, "food")["counts"][0], 0);
        let sleep = stopped("sleep");
        let answer = json!({"type":"Answer","id":"stop","tag":"sleep","answers":[{"tag":"rested","value":"4"}]});
        let result = request(saved(&sleep), answer.clone());
        assert_eq!(result["spans"], sleep["spans"]);
        assert_eq!(result["entries"][0]["text"], "#sleep(900) #rested(4)");
        assert_eq!(tracker(&result, "groggy")["counts"][0], 0);
        assert_eq!(tracker(&result, "rested")["days"][0], 4.0);
        fails(&result, answer);
        let restored = request("", json!({"type":"Import","file":saved(&result)}));
        assert_eq!(saved(&restored), saved(&result));
        let removed = request(saved(&result), json!({"type":"Remove","tag":"rested"}));
        assert_eq!(removed["entries"], result["entries"]);
        assert_eq!(
            tracker(&removed, "sleep")["tracker"]["after"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let mut edit = tracker(&removed, "groggy")["tracker"].clone();
        edit["type"] = json!("Update");
        edit["kind"] = json!("Timer");
        let changed = request(saved(&removed), edit);
        assert_eq!(tracker(&changed, "sleep")["tracker"]["after"], json!([]));
    }

    #[test]
    fn only_explicit_valid_linked_answers_are_accepted() {
        let sleep = stopped("sleep");
        for (tag, value) in [
            ("energy", "3"),
            ("rested", ""),
            ("rested", "2.5"),
            ("rested", "6"),
            ("rested", "NaN"),
        ] {
            fails(
                &sleep,
                json!({"type":"Answer","id":"stop","tag":"sleep","answers":[{"tag":tag,"value":value}]}),
            );
        }
        let mut edit = tracker(&sleep, "sleep")["tracker"].clone();
        edit["type"] = json!("Update");
        for target in ["sleep", "missing", "groggy"] {
            edit["after"][1]["tag"] = json!(target);
            fails(&sleep, edit.clone());
        }
        let done = request(
            saved(&stopped("exercise")),
            json!({"type":"Answer","tag":"exercise","id":"stop",
          "answers":[{"tag":"activity","value":"Hill walk"},{"tag":"effort","value":"3"}]}),
        );
        assert_eq!(
            done["entries"][0]["text"],
            "#exercise(900) #activity Hill walk #effort(3)"
        );
    }

    #[test]
    fn morning_survey_uses_one_timer_and_preserves_local_settings() {
        let backup = json!({"type":"Import","file":json!({"version":"6.1","files":{
            "data/books/2023-11-1":[{"_id":"wake","note":"#sleep(3600)","end":"2023-11-14T23:13:20.456+01:00"}],
            "data/books/2023-11-1_last":"2023-11-14T22:13:20.456Z",
            "trackers.json":{
                "sleep":{"type":"timer"},"work":{"type":"timer"},"mood":{"type":"range"},"energy":{"type":"range"},
                "survey":{"type":"note","note":"#sleep #mood #energy #Mood #unknown"},
                "ambiguous":{"type":"note","note":"#work #sleep #mood"}
            }
        }}).to_string()});
        let preview = request("", backup.clone());
        assert_eq!(preview["entries"][0]["at"], 1_700_000_000_456.0);
        assert_eq!(preview["report"]["skipped"], 0);
        assert_eq!(preview["report"]["surveys"], json!(["sleep"]));
        assert_eq!(
            tracker(&preview, "sleep")["tracker"]["after"],
            json!([{"tag":"mood","prompt":""},{"tag":"energy","prompt":""}])
        );
        let local = stopped("sleep");
        let merged = request(saved(&local), backup.clone());
        assert_eq!(
            tracker(&merged, "sleep")["tracker"],
            tracker(&local, "sleep")["tracker"]
        );
        assert_eq!(merged["report"]["surveys"], json!([]));
        assert_eq!(saved(&request(saved(&merged), backup)), saved(&merged));
    }

    #[test]
    fn starter_setup_fills_gaps_and_leaves_local_routines_alone() {
        let backup = json!({"events":[{"end":1_700_000_000,"note":"Lunch"}],"trackers":{
            "sleep":{"type":"timer"},"energy":{"type":"range"},
            "routine":{"type":"note","note":"#sleep #energy"},
            "exercise":{"type":"timer","started":1_700_000_000},
            "activity":{"type":"timer"}
        }});
        let old = request("", json!({"type":"Import","file":backup.to_string()}));
        let setup = json!({"type":"SetupTimers"});
        let added = request(saved(&old), setup.clone());
        assert_eq!(added["entries"], old["entries"]);
        assert_eq!(tracker(&added, "sleep"), tracker(&old, "sleep"));
        assert_eq!(tracker(&added, "exercise"), tracker(&old, "exercise"));
        assert_eq!(
            tracker(&added, "eating")["tracker"]["after"][0]["tag"],
            "food"
        );
        assert_eq!(tracker(&added, "food")["tracker"]["kind"], "Note");
        assert_eq!(added["report"]["surveys"], json!(["eating"]));
        let stop = request(
            saved(&added),
            json!({"type":"Timer","tag":"exercise","at":1_700_001_000_000_u64,"id":"stop"}),
        );
        let next = request(saved(&stop), setup.clone());
        assert_eq!(next["report"]["surveys"], json!(["exercise"]));
        assert_eq!(
            tracker(&next, "exercise")["tracker"]["after"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(tracker(&next, "activity")["tracker"]["kind"], "Timer");
        assert_eq!(saved(&request(saved(&next), setup)), saved(&next));
    }

    #[test]
    fn repeated_routines_use_distinct_stops_and_eligible_tags() {
        let first = json!({"_id":"a","end":1_700_000_000,"note":"#sleep(3600) #mood #MOOD #rested(1) #rested(2) #auto #routine"});
        let file = json!({"version":"6.1","files":{
            "trackers.json":{"sleep":{"type":"timer","include":"#auto"},"mood":{"type":"range"},
              "rested":{"type":"range"},"auto":{"type":"tick"},"routine":{"type":"note","note":"#mood"}},
            "books/a":[first,first],
            "books/b":[
              {"_id":"b","end":1_700_001_000,"note":"#sleep(7:45) #auto #routine"},
              {"_id":"c","end":1_700_001_180,"note":"#mood(3) #unknown"},
              {"_id":"d","end":1_700_001_181,"note":"#rested(4)"},
              {"_id":"e","end":1_700_002_000,"note":"#sleep(600)"}
            ]
        }});
        let import = json!({"type":"Import","file":file.to_string()});
        let preview = request("", import.clone());
        let link = json!({"timer":"sleep","tag":"mood"});
        assert_eq!(
            preview["report"]["suggestions"],
            json!([{"link":link,"together":2,"stops":3}])
        );
        assert_eq!(tracker(&preview, "sleep")["tracker"]["after"], json!([]));
        let repeat = request(saved(&preview), import.clone());
        assert_eq!(repeat["report"]["added"], 0);
        assert_eq!(
            repeat["report"]["suggestions"],
            preview["report"]["suggestions"]
        );
        let accepted = request(
            saved(&repeat),
            json!({"type":"LinkQuestions","links":[link]}),
        );
        let merged = request(saved(&accepted), import);
        assert_eq!(merged["report"]["suggestions"], json!([]));
        assert_eq!(merged["entries"], preview["entries"]);
        assert_eq!(saved(&merged), saved(&accepted));
        let edited = request(
            saved(&preview),
            json!({"type":"Edit","id":"nomie:a","at":1_700_000_000_000_u64,"text":"#sleep(3600)"}),
        );
        let updated = request(
            saved(&edited),
            json!({"type":"Import","file":file.to_string()}),
        );
        assert_eq!(updated["report"]["suggestions"], json!([]));
    }

    #[test]
    fn separate_notes_require_one_matching_stop() {
        for extra in ["#walk(30)", "#sleep(40) #walk(10)"] {
            let file = json!({"trackers":{"walk":{"type":"timer"},"sleep":{"type":"timer"},"mood":{"type":"range"}},
            "events":[{"end":1_700_000_100,"note":"#sleep(5) #mood(1)"},
                      {"end":1_700_000_800,"note":"#mood(2)"},
                      {"end":1_700_000_790,"note":extra},
                      {"end":1_700_000_700,"note":"#sleep(30)"}]});
            let view = request("", json!({"type":"Import","file":file.to_string()}));
            assert_eq!(view["report"]["suggestions"], json!([]));
        }
    }

    #[test]
    fn new_links_append_once_and_only_fire_on_stop() {
        let original = request("", json!({"type":"Open"}));
        let link = json!({"timer":"sleep","tag":"energy"});
        let action = json!({"type":"LinkQuestions","links":[link]});
        let updated = request(saved(&original), action.clone());
        fails(&updated, action);
        fails(
            &original,
            json!({"type":"LinkQuestions","links":[link,{"timer":"sleep","tag":"focus"}]}),
        );
        let start = request(
            saved(&updated),
            json!({"type":"Timer","tag":"sleep","at":1000,"id":"start"}),
        );
        assert_eq!(start["report"]["questions"], json!([]));
        let stop = request(
            saved(&start),
            json!({"type":"Timer","tag":"sleep","at":2000,"id":"stop"}),
        );
        let mut expected = tracker(&original, "sleep")["tracker"]["after"].clone();
        expected
            .as_array_mut()
            .unwrap()
            .push(json!({"tag":"energy","prompt":""}));
        assert_eq!(stop["report"]["questions"], expected);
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
    #[test]
    fn preserves_variants_across_reordered_books_edits_and_restore() {
        let row = |note| json!({"_id":"same","note":note,"end":1_700_000_010});
        let bring = |events: Value| json!({"type":"Import","file":events.to_string()});
        let initial = request("", bring(json!([row("a"), row("b"), row("a")])));
        assert_eq!(initial["report"]["added"], 2);
        assert_eq!(initial["report"]["duplicates"], 1);
        assert_eq!(initial["report"]["variants"], 1);
        let edited = request(
            saved(&initial),
            json!({"type":"Edit","at":1_700_000_010_000_u64,"id":"nomie:same","text":"correction"}),
        );
        let restored = request("", bring(serde_json::from_str(saved(&edited)).unwrap()));
        let repeated = request(saved(&restored), bring(json!([row("b"), row("a")])));
        assert_eq!(saved(&edited), saved(&repeated));
        let more = request(saved(&repeated), bring(json!([row("c")])));
        assert_eq!(more["entries"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn historical_totals_keep_text_and_distinguish_survey_defaults() {
        let file = json!({"files":{
            "trackers.json":{"pages":{"type":"value"},"walk":{"type":"value","uom":"km"},
            "sleep":{"type":"timer","started":1_700_000_000},"survey":{"type":"note","note":"#sleep #pages"}},
            "events.json":[{"end":1_700_000_010,"note":"#pages(10+5) #walk(1.6mile) #pages(bad) #sleep(1)"},
            {"end":1_700_000_020,"note":"#survey #sleep(1) #pages(2)"},
            {"end":1_700_000_030,"lat":51.5,"lng":-0.2,"location":"Office","note":""}]
        }});
        let view = request("", json!({"type":"Import","file":file.to_string()}));
        assert_eq!(view["report"]["added"], 3);
        assert_eq!(view["report"]["unparsed"], 1);
        assert_eq!(view["report"]["placeholders"], 1);
        assert_eq!(view["spans"].as_array().unwrap().len(), 1);
        assert_eq!(tracker(&view, "pages")["days"][1], 17.0);
        assert_eq!(tracker(&view, "walk")["days"][1], 2.574_950_4);
        assert_eq!(view["entries"][1]["text"], "#survey #sleep(1) #pages(2)");
        let stopped = request(
            saved(&view),
            json!({"type":"LinkQuestions","links":[],"dismiss":["sleep"]}),
        );
        assert_eq!(tracker(&stopped, "sleep")["tracker"]["started"], 0.0);
        assert_eq!(stopped["entries"], view["entries"]);
        assert_eq!(stopped["spans"], view["spans"]);
        let restored = request("", json!({"type":"Import","file":saved(&stopped)}));
        assert_eq!(saved(&restored), saved(&stopped));
        assert!(saved(&restored).contains("51.5"));
    }
}
