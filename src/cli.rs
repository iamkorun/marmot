use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use crate::fix;
use crate::report;
use crate::scanner::{self, ScanOptions};

/// Outcome of a scan, mapped to exit codes by main:
///   Clean       -> 0
///   Suggestions -> 1   (untracked risky files / large files)
///   Tracked     -> 2   (real leak: a tracked file is risky)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanOutcome {
    Clean,
    Suggestions,
    Tracked,
}

#[derive(Parser, Debug)]
#[command(
    name = "marmot",
    version,
    about = "Audit your repo for files that should be in .gitignore",
    long_about = None
)]
pub struct Args {
    /// Path to scan
    #[arg(long, default_value = ".")]
    pub path: PathBuf,

    /// Max file size in MB before flagging as a large file
    #[arg(long, default_value_t = 5)]
    pub max_size: u64,

    /// Disable colored output
    #[arg(long)]
    pub no_color: bool,

    /// Output machine-readable JSON
    #[arg(long)]
    pub json: bool,

    /// Append missing suggestions to .gitignore
    #[arg(long)]
    pub fix: bool,

    /// Quiet mode (only errors and findings)
    #[arg(short, long, conflicts_with = "verbose")]
    pub quiet: bool,

    /// Verbose mode (show every finding grouped)
    #[arg(short, long, conflicts_with = "quiet")]
    pub verbose: bool,
}

/// Run a scan and return its outcome. The caller (main) maps the outcome
/// to a process exit code.
pub fn run(args: Args) -> Result<ScanOutcome> {
    let opts = ScanOptions {
        max_size_bytes: args.max_size.saturating_mul(1024 * 1024),
    };
    let report = scanner::scan(&args.path, &opts)?;

    if args.fix {
        let n = fix::append_suggestions(&args.path, &report)?;
        if !args.quiet {
            eprintln!("marmot: appended {n} suggestion(s) to .gitignore");
        }
    }

    if args.json {
        let s = serde_json::to_string_pretty(&report)?;
        println!("{s}");
    } else {
        report::print_human(&report, args.quiet, args.verbose);
    }

    if report.findings.is_empty() {
        Ok(ScanOutcome::Clean)
    } else if report.findings.iter().any(|f| f.tracked) {
        Ok(ScanOutcome::Tracked)
    } else {
        Ok(ScanOutcome::Suggestions)
    }
}
