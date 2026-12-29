//! Commands callable from the frontend. Keep them to one line that delegates to `app-core`.

use app_core::{Change, ProfilesError, Review};

#[tauri::command(async)]
pub(crate) fn review(file: &str, plan: &str) -> Result<Review, ProfilesError> {
    app_core::review(file, plan)
}

#[tauri::command(async)]
pub(crate) fn change(file: &str, plan: &str, change: Change) -> Result<Review, ProfilesError> {
    app_core::change(file, plan, change)
}

#[tauri::command(async)]
pub(crate) fn lines_to_save(file: &str, plan: &str) -> Result<String, ProfilesError> {
    app_core::lines_to_save(file, plan)
}
