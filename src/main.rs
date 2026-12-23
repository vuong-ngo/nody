//! File: `src/main.rs`
//! Description: Thin binary entry point for `nody`. Parses CLI arguments,
//! selects TUI or plain output based on TTY detection, and maps exit codes.

use std::io::{self, IsTerminal};
use std::process::ExitCode;

use clap::Parser;
use nody::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let stdout = io::stdout();
    let is_tty = stdout.is_terminal();
    let mut handle = stdout.lock();

    if let Err(err) = nody::execute(&cli, &mut handle, is_tty) {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
