//! File: `src/lib.rs`
//! Description: Core library root for `nody` — exports public modules (`action`,
//! `app`, `cli`, `error`, `loader`, `markdown`, `terminal`, `ui`) and CLI/TUI runners.

pub mod action;
pub mod app;
pub mod cli;
pub mod error;
pub mod loader;
pub mod markdown;
pub mod terminal;
pub mod ui;

use std::io::Write;

use crossterm::event;

pub use action::Action;
pub use app::App;
pub use cli::Cli;
pub use error::AppError;
pub use loader::{LoadedFile, load_file};
pub use markdown::Document;
pub use terminal::{TerminalSession, should_quit_on_key};

/// Returns the application banner with the current crate version.
///
/// # Examples
///
/// ```
/// assert!(nody::app_banner().starts_with("nody v"));
/// ```
pub fn app_banner() -> String {
    format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// Loads the requested file and writes its normalized content to `out` (non-TTY mode).
pub fn run(cli: &Cli, out: &mut impl Write) -> Result<(), AppError> {
    execute(cli, out, false)
}

/// Executes `nody` in interactive TUI mode when `is_tty` is `true`, or plain stdout mode otherwise.
pub fn execute(cli: &Cli, out: &mut impl Write, is_tty: bool) -> Result<(), AppError> {
    let loaded = load_file(&cli.file)?;
    if is_tty {
        return run_tui(&loaded);
    }

    out.write_all(loaded.content.as_bytes())
        .map_err(|source| AppError::Output { source })?;
    Ok(())
}

/// Runs the interactive TUI event loop (`Event -> Action -> App::update -> ui::draw`).
pub fn run_tui(file: &LoadedFile) -> Result<(), AppError> {
    let mut session = TerminalSession::enter()?;
    let (width, height) = session.size()?;
    let mut app = App::new(file.clone(), width, height);

    while !app.should_quit() {
        session.draw(|frame| ui::draw(frame, &app))?;

        let raw_event = event::read().map_err(|source| AppError::Terminal { source })?;
        if let Some(action) = action::from_event(&raw_event) {
            app.update(action);
        }
    }

    session.restore()
}
