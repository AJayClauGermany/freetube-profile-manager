use std::{
    fs::{self, File},
    io::{self, Write as _},
    path::{Path, PathBuf},
};

use crate::FreeTubeError;

/// Next to the file, so that people find it when they need it.
const COPY_NAME: &str = "profiles.before-profile-manager.db";

#[derive(Debug)]
pub(crate) struct ProfilesFile {
    path: PathBuf,
}

impl ProfilesFile {
    /// Someone who switched to another way of installing FreeTube has several. Takes the one that was
    /// used last.
    pub(crate) fn find(candidates: &[PathBuf]) -> Result<Self, FreeTubeError> {
        let latest = candidates
            .iter()
            .filter_map(|path| Some((fs::metadata(path).ok()?.modified().ok()?, path)))
            .max();
        match latest {
            Some((_, path)) => Ok(Self { path: path.clone() }),
            None => Err(FreeTubeError::NotFound {
                searched: candidates
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect(),
            }),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn read(&self) -> Result<String, FreeTubeError> {
        Ok(fs::read_to_string(&self.path)?)
    }

    /// If the computer stops halfway, the last line is incomplete, and FreeTube skips it.
    pub(crate) fn append(&self, expected: &str, lines: &str) -> Result<(), FreeTubeError> {
        if self.read()? != expected {
            return Err(FreeTubeError::Outdated);
        }
        fs::copy(&self.path, self.path.with_file_name(COPY_NAME))?;

        let separator = if expected.is_empty() || expected.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let mut file = File::options().append(true).open(&self.path)?;
        file.write_all(format!("{separator}{lines}").as_bytes())?;
        file.sync_all()?;
        Ok(())
    }
}

impl From<io::Error> for FreeTubeError {
    fn from(error: io::Error) -> Self {
        tracing::error!(?error, "could not access FreeTube's file");
        Self::Failed {
            message: error.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;

    fn file_with(directory: &Path, text: &str) -> ProfilesFile {
        let path = directory.join("profiles.db");
        fs::write(&path, text).unwrap();
        ProfilesFile { path }
    }

    #[test]
    fn adds_lines_and_keeps_a_copy() {
        for (before, after) in [("a\n", "a\nb\n"), ("a", "a\nb\n"), ("", "b\n")] {
            let directory = tempfile::tempdir().unwrap();
            let file = file_with(directory.path(), before);
            file.append(before, "b\n").unwrap();
            assert_eq!(file.read().unwrap(), after);
            let copy = fs::read_to_string(directory.path().join(COPY_NAME)).unwrap();
            assert_eq!(copy, before);
        }
    }

    #[test]
    fn leaves_a_file_alone_that_changed() {
        let directory = tempfile::tempdir().unwrap();
        let file = file_with(directory.path(), "a\nchanged by FreeTube\n");
        assert!(matches!(
            file.append("a\n", "b\n"),
            Err(FreeTubeError::Outdated)
        ));
        assert_eq!(file.read().unwrap(), "a\nchanged by FreeTube\n");
    }

    #[test]
    fn finds_the_file_that_was_used_last() {
        let directory = tempfile::tempdir().unwrap();
        let paths = ["old", "new", "missing"].map(|name| directory.path().join(name));
        for (path, age) in paths.iter().zip([60, 0]) {
            let file = File::create(path).unwrap();
            let modified = SystemTime::now() - Duration::from_secs(age);
            file.set_modified(modified).unwrap();
        }
        let found = ProfilesFile::find(&paths).unwrap();
        assert_eq!(found.path(), directory.path().join("new"));
    }

    #[test]
    fn says_where_it_looked() {
        let error = ProfilesFile::find(&["/nowhere/profiles.db".into()]).unwrap_err();
        assert!(matches!(
            error,
            FreeTubeError::NotFound { searched } if searched == ["/nowhere/profiles.db"]
        ));
    }
}
