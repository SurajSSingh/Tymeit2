//! `app-core` for the browser. Keep functions to one line that delegates to `app-core`.

#![expect(
    clippy::missing_errors_doc,
    reason = "the error of every function here only means that converting the result failed"
)]

pub mod outcome;

use app_core::About;
use tsify::{Ts, Tsify as _};
use wasm_bindgen::{JsError, prelude::wasm_bindgen};

/// See `app_core::about`.
#[wasm_bindgen]
pub fn about() -> Result<Ts<About>, JsError> {
    Ok(app_core::about().into_ts()?)
}

/// Runs once, when the module loads. Panics and logs go to the browser's console.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
    wasm_tracing::set_as_global_default();
}

/// See `app_core::journal`.
#[wasm_bindgen]
pub fn journal(
    saved: &str,
    action: &Ts<app_core::Action>,
    days: &[f64],
) -> Result<Ts<app_core::JournalView>, JsError> {
    Ok(app_core::journal(saved, action.to_rust()?, days).into_ts()?)
}

/// See `app_core::preview`.
#[wasm_bindgen]
pub fn preview(
    saved: &str,
    file: String,
    days: &[f64],
    progress: &js_sys::Function,
) -> Result<Ts<app_core::JournalView>, JsError> {
    Ok(
        app_core::preview(saved, file, days, |message, done, total| {
            drop(progress.call3(
                &wasm_bindgen::JsValue::NULL,
                &message.into(),
                &done.into(),
                &total.into(),
            ));
        })
        .into_ts()?,
    )
}
