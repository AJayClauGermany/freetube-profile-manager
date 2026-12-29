//! `app-core` for the browser. Keep functions to one line that delegates to `app-core`.

#![expect(
    clippy::missing_errors_doc,
    reason = "the error of every function here only means that converting the result failed"
)]

pub mod outcome;

use app_core::{Change, ProfilesError, Review};
use tsify::{Ts, Tsify as _};
use wasm_bindgen::{JsError, prelude::wasm_bindgen};

use crate::outcome::outcomes;

outcomes! {
    /// What `review` and `change` return.
    ReviewOutcome = Result<Review, ProfilesError>;
    /// What `lines_to_save` returns.
    LinesOutcome = Result<String, ProfilesError>;
}

/// See `app_core::review`.
#[wasm_bindgen]
pub fn review(file: &str, plan: &str) -> Result<Ts<ReviewOutcome>, JsError> {
    Ok(ReviewOutcome::from(app_core::review(file, plan)).into_ts()?)
}

/// See `app_core::change`.
#[wasm_bindgen]
#[expect(
    clippy::needless_pass_by_value,
    reason = "wasm-bindgen only accepts it by value"
)]
pub fn change(file: &str, plan: &str, change: Ts<Change>) -> Result<Ts<ReviewOutcome>, JsError> {
    Ok(ReviewOutcome::from(app_core::change(file, plan, change.to_rust()?)).into_ts()?)
}

/// See `app_core::lines_to_save`.
#[wasm_bindgen(js_name = linesToSave)]
pub fn lines_to_save(file: &str, plan: &str) -> Result<Ts<LinesOutcome>, JsError> {
    Ok(LinesOutcome::from(app_core::lines_to_save(file, plan)).into_ts()?)
}

/// Runs once, when the module loads. Panics and logs go to the browser's console.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
    wasm_tracing::set_as_global_default();
}
