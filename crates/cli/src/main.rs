//! Command-line interface to `app-core`.

use std::{
    fs,
    io::{self, Write as _},
    path::PathBuf,
};

use anyhow::Context as _;
use clap::{Parser, Subcommand};
use tracing_subscriber::{EnvFilter, filter::LevelFilter, fmt::format::FmtSpan};

/// Command-line arguments.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List the profiles in FreeTube's file, with their number of channels.
    Profiles {
        /// Where profiles.db is, or a file with subscriptions that FreeTube exported.
        file: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let Cli { command } = Cli::parse();

    // Logs go to stderr so stdout stays usable in pipes. `RUST_LOG=debug` shows more than warnings,
    // including how long each `#[tracing::instrument]` function took.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::WARN.into())
                .from_env_lossy(),
        )
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(io::stderr)
        .init();

    match command {
        Command::Profiles { file } => {
            let text = fs::read_to_string(&file)
                .with_context(|| format!("could not read {}", file.display()))?;
            let review = app_core::review(&text, "")?;
            let mut out = io::stdout().lock();
            for profile in &review.profiles {
                writeln!(out, "{:>5}  {}", profile.size, profile.name)?;
            }
            let covered = review.channels.iter().filter(|channel| channel.is_covered);
            writeln!(
                out,
                "{} of {} channels are in a profile with at most {} channels.",
                covered.count(),
                review.channels.len(),
                review.limit
            )?;
        }
    }
    Ok(())
}
