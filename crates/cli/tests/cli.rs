//! Runs the real binary.

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::Path,
        process::{Command, Output},
    };

    fn list_profiles(file: &Path) -> Output {
        Command::new(env!("CARGO_BIN_EXE_app"))
            .arg("profiles")
            .arg(file)
            .output()
            .unwrap()
    }

    #[test]
    fn lists_profiles() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("profiles.db");
        let ada = r#"{"id":"UC1","name":"Ada","thumbnail":null}"#;
        let bob = r#"{"id":"UC2","name":"Bob","thumbnail":null}"#;
        let profile = |id: &str, name: &str, channels: &str| {
            format!(
                r##"{{"_id":"{id}","name":"{name}","bgColor":"#000000","textColor":"#FFFFFF","subscriptions":[{channels}]}}"##
            )
        };
        let main = profile("allChannels", "All Channels", &format!("{ada},{bob}"));
        fs::write(&file, format!("{main}\n{}\n", profile("m", "Music", ada))).unwrap();

        let output = list_profiles(&file);
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "    1  Music\n1 of 2 channels are in a profile with at most 124 channels.\n"
        );
    }

    #[test]
    fn reports_errors_on_stderr() {
        let output = list_profiles(Path::new("/nowhere/profiles.db"));
        assert!(!output.status.success());
        assert_eq!(output.stdout, b"");
        assert!(String::from_utf8_lossy(&output.stderr).contains("could not read"));
    }
}
