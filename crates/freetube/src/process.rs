use std::{ffi::OsStr, path::Path};

use sysinfo::{ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, UpdateKind};

use crate::FreeTubeError;

/// Whether FreeTube is open. Also finds it in a Flatpak, whose processes are visible from outside.
///
/// Fails if that cannot be known, because saving while it is open would be lost.
pub(crate) fn is_running() -> Result<bool, FreeTubeError> {
    let mut system = System::new().map_err(|error| FreeTubeError::Failed {
        message: error.to_string(),
    })?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .without_tasks(),
    );
    let is_open = system.processes().values().any(|process| {
        process.status() != ProcessStatus::Zombie && is_freetube(process.name(), process.cmd())
    });
    Ok(is_open)
}

/// Some Linux distributions start FreeTube with an Electron that several programs share. Then only
/// the arguments name it.
fn is_freetube(name: &OsStr, arguments: &[impl AsRef<OsStr>]) -> bool {
    let name = name.to_string_lossy().to_lowercase();
    if name.trim_end_matches(".exe") == "freetube" {
        return true;
    }
    name.starts_with("electron")
        && arguments
            .iter()
            .flat_map(|argument| Path::new(argument).components())
            .any(|part| part.as_os_str().eq_ignore_ascii_case("freetube"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_freetube_and_nothing_else() {
        for (name, arguments, expected) in [
            ("freetube", vec![], true),
            ("FreeTube", vec![], true),
            ("FreeTube.exe", vec![], true),
            ("electron39", vec!["/usr/lib/freetube/app.asar"], true),
            ("electron39", vec!["/usr/lib/signal/app.asar"], false),
            // This app. Linux only keeps the first 15 characters.
            ("freetube-profile-manager", vec![], false),
            ("freetube-profil", vec![], false),
            ("vim", vec!["/home/ada/freetube/notes.md"], false),
        ] {
            let is_found = is_freetube(OsStr::new(name), &arguments);
            assert_eq!(is_found, expected, "{name} {arguments:?}");
        }
    }
}
