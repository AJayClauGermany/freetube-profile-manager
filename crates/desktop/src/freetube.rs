//! Commands that read and write FreeTube's file. Only the desktop app can.

use app_freetube::{FreeTubeError, Snapshot};

#[tauri::command(async)]
pub(crate) fn freetube_read() -> Result<Snapshot, FreeTubeError> {
    app_freetube::read()
}

#[tauri::command(async)]
pub(crate) fn freetube_append(expected: &str, lines: &str) -> Result<(), FreeTubeError> {
    app_freetube::append(expected, lines)
}
