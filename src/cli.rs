//! File: `src/cli.rs`
//! Description: Command-line interface definitions (`nody <FILE>`, `--help`,
//! `--version`) using `clap` derive macros.

use std::path::PathBuf;

use clap::Parser;

/// Lightweight terminal Markdown viewer and plain-text knowledge base.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "nody",
    version,
    about = "The Terminal Knowledge Base — lightweight terminal Markdown viewer",
    long_about = None
)]
pub struct Cli {
    /// Path to the Markdown file to open.
    #[arg(value_name = "FILE")]
    pub file: PathBuf,
}
