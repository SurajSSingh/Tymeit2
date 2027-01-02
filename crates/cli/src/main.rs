//! Command-line interface to `app-core`.

use std::io::{self, Write as _};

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
    /// Say which version this is.
    About,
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
        Command::About => writeln!(io::stdout(), "{}", app_core::about().version)?,
    }
    Ok(())
}
