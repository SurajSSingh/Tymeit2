//! Application logic, independent of how it is delivered.
//!
//! Put behaviour here and keep the crates that expose it (`app-cli`, `app-desktop`) thin.

mod about;

pub use about::{About, about};

mod journal;
pub use journal::{Action, JournalView, journal, preview};
