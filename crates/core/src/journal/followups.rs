//! A timer or survey owns its questions. The finished note owns the answers.

use super::{BTreeSet, Check, Deserialize, Journal, Kind, Report, Serialize, Tracker, seconds};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub(super) struct Question {
    pub(super) tag: String,
    pub(super) prompt: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Answer {
    tag: String,
    value: String,
}

#[derive(Clone, Copy)]
pub(super) enum TimerEvent {
    Started,
    Stopped,
}

impl Journal {
    pub(super) fn setup_timers(&mut self) -> Check<Report> {
        let starter = Self::read(include_str!("starter.json"))?;
        let mut report = Report::default();
        for template in starter.trackers.iter().filter(|t| !t.after.is_empty()) {
            if let Ok(local) = self.tracker(&template.tag)
                && (local.kind != Kind::Timer || local.started != 0.0 || !local.after.is_empty())
            {
                continue;
            }
            let mut questions = Vec::new();
            for question in &template.after {
                let field = starter
                    .trackers
                    .iter()
                    .find(|t| t.tag == question.tag)
                    .ok_or("Missing starter tracker.")?;
                match self.tracker(&field.tag) {
                    Ok(local) if local.kind != field.kind => continue,
                    Ok(_) => (),
                    Err(_) => self.trackers.push(field.clone()),
                }
                questions.push(question.clone());
            }
            if questions.is_empty() {
                continue;
            }
            if let Ok(local) = self.tracker(&template.tag) {
                local.after = questions;
            } else {
                self.trackers.push(Tracker {
                    after: questions,
                    ..template.clone()
                });
            }
            report.surveys.push(template.tag.clone());
        }
        Ok(report)
    }

    pub(super) fn check_questions(&self) -> Check<()> {
        let targets: BTreeSet<_> = self
            .trackers
            .iter()
            .filter(|t| t.kind != Kind::Timer)
            .map(|t| &t.tag)
            .collect();
        for t in &self.trackers {
            let mut seen = BTreeSet::new();
            for q in &t.after {
                if !matches!(t.kind, Kind::Timer | Kind::Note)
                    || t.tag == q.tag
                    || !targets.contains(&q.tag)
                    || !seen.insert(&q.tag)
                {
                    return Err("Choose each follow-up tracker once. Timers cannot be questions.");
                }
            }
        }
        Ok(())
    }

    pub(super) fn unlink(&mut self, tag: &str) {
        for t in &mut self.trackers {
            t.after.retain(|q| q.tag != tag);
        }
    }

    pub(super) fn answer(&mut self, tag: &str, id: &str, answers: &[Answer]) -> Check<()> {
        let response = self.responses(tag, Kind::Timer, answers)?;
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or("Entry not found.")?;
        // The stop action writes exactly one duration. Never overwrite an edit or answer twice.
        if entry
            .text
            .strip_prefix(&format!("#{tag}("))
            .and_then(|s| s.strip_suffix(')'))
            .and_then(seconds)
            .is_none()
        {
            return Err("This timer entry has already changed.");
        }
        entry.text.push(' ');
        entry.text.push_str(&response);
        Ok(())
    }

    pub(super) fn responses(&self, tag: &str, kind: Kind, answers: &[Answer]) -> Check<String> {
        let owner = self
            .trackers
            .iter()
            .find(|t| t.tag == tag && t.kind == kind)
            .ok_or("Tracker not found.")?;
        let mut parts = Vec::new();
        for q in &owner.after {
            if let Some(answer) = answers.iter().find(|a| a.tag == q.tag) {
                let tracker = self
                    .trackers
                    .iter()
                    .find(|t| t.tag == q.tag)
                    .ok_or("Tracker not found.")?;
                parts.push(tracker.read_answer(answer.value.trim())?);
            }
        }
        if parts.is_empty() || parts.len() != answers.len() {
            return Err("Choose an answer for a linked tracker.");
        }
        Ok(parts.join(" "))
    }
}

impl Tracker {
    pub(super) fn questions_for(&self, event: TimerEvent) -> &[Question] {
        match event {
            TimerEvent::Started => &[],
            TimerEvent::Stopped => &self.after,
        }
    }

    fn read_answer(&self, value: &str) -> Check<String> {
        if value.is_empty() {
            return Err("Leave unanswered questions blank.");
        }
        let tag = &self.tag;
        match self.kind {
            Kind::Note => Ok(format!("#{tag} {value}")),
            Kind::Choice if self.picks.iter().any(|p| p.trim() == value) => {
                Ok(format!("#{tag}({value})"))
            }
            Kind::Choice => Err("Choose a value from the list."),
            Kind::Timer => Err("Timers cannot be questions."),
            Kind::Count | Kind::Scale | Kind::Number => {
                let n = value
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite())
                    .ok_or("Enter a number.")?;
                if self.kind == Kind::Count && (n < 0.0 || n.fract() != 0.0) {
                    return Err("Enter a whole count of zero or more.");
                }
                if self.kind == Kind::Scale {
                    let steps = (n - self.min) / self.step;
                    if !(self.min..=self.max).contains(&n)
                        || !steps.is_finite()
                        || (steps - steps.round()).abs() > 1e-7
                    {
                        return Err("Choose a value on the scale.");
                    }
                }
                Ok(format!("#{tag}({n})"))
            }
        }
    }
}
