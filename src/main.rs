use std::process::ExitCode;

use clap::Parser;

use crate::cli::ScanOutcome;

mod cli;
mod fix;
mod report;
mod scanner;

fn main() -> ExitCode {
    let args = cli::Args::parse();
    if args.no_color {
        colored::control::set_override(false);
    }
    match cli::run(args) {
        // Exit codes are part of the public API — see README "Exit Codes" table.
        // 0 = clean repo, 1 = untracked suggestions, 2 = tracked secret/leak,
        // 3 = internal error (rare; reserved so 2 stays meaningful for CI gates).
        Ok(ScanOutcome::Clean) => ExitCode::from(0),
        Ok(ScanOutcome::Suggestions) => ExitCode::from(1),
        Ok(ScanOutcome::Tracked) => ExitCode::from(2),
        Err(e) => {
            eprintln!("marmot: error: {e:#}");
            ExitCode::from(3)
        }
    }
}
