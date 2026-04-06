use std::process::ExitCode;

use clap::Parser;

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
        Ok(true) => ExitCode::from(0),
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("marmot: error: {e:#}");
            ExitCode::from(2)
        }
    }
}
