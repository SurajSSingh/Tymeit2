//! Commands callable from the frontend. Keep them to one line that delegates to `app-core`.

use app_core::About;

#[tauri::command]
pub(crate) fn about() -> About {
    app_core::about()
}

#[tauri::command]
pub(crate) fn journal(
    saved: &str,
    action: app_core::Action,
    days: Vec<f64>,
) -> app_core::JournalView {
    app_core::journal(saved, action, days)
}
