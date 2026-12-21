//! Core library for `nody` — The Terminal Knowledge Base.
//!
//! Application logic lives in this crate so integration tests under `tests/`
//! can exercise the public API directly while `src/main.rs` stays thin.

/// Returns the application banner with the current crate version.
pub fn app_banner() -> String {
    format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_banner_includes_name_and_version() {
        let banner = app_banner();
        assert!(banner.starts_with("nody v"));
    }
}
