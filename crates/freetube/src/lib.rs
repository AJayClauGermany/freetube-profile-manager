//! FreeTube's own file with profiles, on this computer.
//!
//! FreeTube reads the file when it starts, keeps everything in memory, and writes all of it again
//! when its window closes. Whatever another program wrote in between is gone then. So this only adds
//! to the file while FreeTube is closed. It adds lines at the end, as FreeTube itself does, and
//! never changes or removes what is there.

mod file;
mod process;

use std::path::PathBuf;

use serde::Serialize;

use crate::{file::ProfilesFile, process::is_running};

/// FreeTube's profiles at one moment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Where the file is.
    pub path: String,
    /// Everything in it.
    pub text: String,
    /// Whether FreeTube is open, so that nothing can be saved.
    pub is_running: bool,
}

/// Why FreeTube's profiles could not be read or saved.
#[derive(Debug, thiserror::Error, Serialize, specta::Type)]
#[serde(tag = "_tag")]
pub enum FreeTubeError {
    /// There is no file where FreeTube usually has it.
    #[error("FreeTube has no profiles on this computer")]
    NotFound {
        /// Where it could have been.
        searched: Vec<String>,
    },
    /// FreeTube is open, and would undo what is saved now.
    #[error("FreeTube is open")]
    Running,
    /// The file is not the one that the changes were made for.
    #[error("FreeTube changed its profiles in the meantime")]
    Outdated,
    /// The file could not be read or written.
    #[error("{message}")]
    Failed {
        /// The reason, from the operating system.
        message: String,
    },
}

/// Reads the profiles. Works at any time, because FreeTube writes each change down at once.
///
/// # Errors
///
/// Returns an error if there is no file or if it cannot be read.
pub fn read() -> Result<Snapshot, FreeTubeError> {
    let file = ProfilesFile::find(&candidates())?;
    Ok(Snapshot {
        text: file.read()?,
        path: file.path().display().to_string(),
        is_running: is_running()?,
    })
}

/// Adds `lines` to the file, if it still says `expected`. Keeps a copy of the file as it was.
///
/// # Errors
///
/// Returns an error if FreeTube is open, or if the file has changed or cannot be written.
pub fn append(expected: &str, lines: &str) -> Result<(), FreeTubeError> {
    let file = ProfilesFile::find(&candidates())?;
    if is_running()? {
        return Err(FreeTubeError::Running);
    }
    file.append(expected, lines)
}

/// Where FreeTube keeps its profiles: as a normal program, and as a Flatpak.
fn candidates() -> Vec<PathBuf> {
    let normal = dirs::config_dir();
    let flatpak = dirs::home_dir()
        .filter(|_| cfg!(target_os = "linux"))
        .map(|home| home.join(".var/app/io.freetubeapp.FreeTube/config"));
    [normal, flatpak]
        .into_iter()
        .flatten()
        .map(|directory| directory.join("FreeTube").join("profiles.db"))
        .collect()
}
