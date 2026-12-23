//! File: `src/lib.rs`
//! Description: Core library root for `nody` — exports public modules (`cli`,
//! `error`, `loader`) and application orchestration (`run`) for binary and test use.

pub mod cli;
pub mod error;
pub mod loader;

use std::io::Write;

pub use cli::Cli;
pub use error::AppError;
pub use loader::{LoadedFile, load_file};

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

/// Executes the `nody` CLI workflow, loading the requested file and writing its content to `out`.
pub fn run(cli: &Cli, out: &mut impl Write) -> Result<(), AppError> {
    let loaded = load_file(&cli.file)?;
    out.write_all(loaded.content.as_bytes())
        .map_err(|source| AppError::Output { source })?;
    Ok(())
}
