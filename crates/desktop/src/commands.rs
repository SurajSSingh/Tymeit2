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

#[tauri::command(async)]
pub(crate) fn preview(
    saved: &str,
    file: String,
    days: Vec<f64>,
    on_progress: tauri::ipc::Channel<(String, u32, u32)>,
) -> app_core::JournalView {
    app_core::preview(saved, file, days, move |message, done, total| {
        drop(on_progress.send((message, done, total)));
    })
}
