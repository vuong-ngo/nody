//! File: `src/main.rs`
//! Description: Thin binary entry point for `nody`. Parses CLI arguments,
//! invokes the core library runner, and maps errors to standard exit codes.

use std::io;
use std::process::ExitCode;

use clap::Parser;
use nody::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut stdout = io::stdout().lock();

    if let Err(err) = nody::run(&cli, &mut stdout) {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
