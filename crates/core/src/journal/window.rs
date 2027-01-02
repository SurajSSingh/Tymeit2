//! Separate the selected week from older notes for stores with atomic paired writes.
//! The public backup always stays a single version-one document.
use super::{Check, Entry, Journal, Sources};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct History {
    entries: Vec<Entry>,
    sources: Sources,
}

impl Journal {
    pub(super) fn unpack(saved: &str) -> Check<Self> {
        let invalid = |_| "Cannot read the Tymeit journal. Nothing has been changed.";
        let Some((active, past)) = saved.split_once("\n--history--\n") else {
            return serde_json::from_str(saved).map_err(invalid);
        };
        let mut journal: Self = serde_json::from_str(active).map_err(invalid)?;
        let history: History = serde_json::from_str(past).map_err(invalid)?;
        journal.entries.extend(history.entries);
        journal.sources.extend(history.sources);
        Ok(journal)
    }

    pub(super) fn into_parts(mut self, days: &[f64]) -> Check<(Vec<Entry>, String, String)> {
        let Some(start) = days.first() else {
            return Ok((self.entries, String::new(), String::new()));
        };
        let n = self.entries.partition_point(|e| e.at >= *start);
        if self.entries.len() < 512 || n == self.entries.len() {
            return Ok((self.entries, String::new(), String::new()));
        }
        let entries = self.entries.split_off(n);
        let mut sources = std::mem::take(&mut self.sources);
        for e in &self.entries {
            if let Some(source) = sources.remove(&e.id) {
                self.sources.insert(e.id.clone(), source);
            }
        }
        let history = History { entries, sources };
        let invalid = |_| "Could not prepare journal storage.";
        let active = serde_json::to_string(&self).map_err(invalid)?;
        let past = serde_json::to_string(&history).map_err(invalid)?;
        self.entries.extend(history.entries);
        Ok((self.entries, active, past))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Action, JournalView, journal};
    use serde_json::json;

    #[test]
    fn bounded_writes_preserve_every_older_entry_source_and_interval() {
        let rows: Vec<_> = (1..=1000)
            .map(|n| json!({"_id":n.to_string(),"end":1_700_000_000+n,"note":"#focus(5)","location":"home"}))
            .collect();
        let file = json!({"trackers":{"focus":{"type":"timer"}},"events":rows}).to_string();
        let days = [1_700_000_990_000.0, 1_700_002_000_000.0];
        let JournalView::Ready {
            active,
            history,
            saved,
            ..
        } = journal("", Action::Import { file }, days)
        else {
            panic!()
        };
        assert!(active.len() < saved.len() / 20);
        let mut recent = active;
        let mut full = saved;
        for at in [1_700_001_010_000.0, 1_700_001_015_000.0] {
            let action = Action::Timer {
                tag: "focus".into(),
                id: "stop".into(),
                at,
            };
            let JournalView::Ready { saved, .. } = journal(&recent, action.clone(), days) else {
                panic!()
            };
            recent = saved;
            let JournalView::Ready { saved, .. } = journal(&full, action, days) else {
                panic!()
            };
            full = saved;
        }
        let combined = format!("{recent}\n--history--\n{history}");
        let JournalView::Ready { saved, spans, .. } = journal(&combined, Action::Open, days) else {
            panic!()
        };
        assert_eq!(saved, full);
        assert_eq!(spans.len(), 1001);
        assert!(matches!(
            journal(&format!("{recent}\n--history--\n"), Action::Open, days),
            JournalView::Error { .. }
        ));
    }
}
