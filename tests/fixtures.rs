//! File: `tests/fixtures.rs`
//! Description: End-to-end fixture invariant tests ensuring every file under `tests/fixtures/`
//! loads cleanly, renders across terminal widths without panicking, and passes CLI binary runs.

use std::path::PathBuf;
use std::time::Instant;

use assert_cmd::cargo::cargo_bin_cmd;
use nody::markdown::render;
use nody::{Action, App, load_file};
use predicates::prelude::*;
use unicode_width::UnicodeWidthStr;

const ALL_FIXTURES: &[&str] = &[
    "empty.md",
    "showcase.md",
    "unicode_vietnamese.md",
    "nested_lists.md",
    "malformed.md",
    "large.md",
];

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn all_fixtures_load_and_render_across_terminal_widths_without_panicking() {
    for &name in ALL_FIXTURES {
        let loaded = load_file(&fixture_path(name))
            .unwrap_or_else(|err| panic!("fixture '{name}' failed to load: {err}"));

        for width in [0_u16, 1, 10, 20, 40, 80, 120] {
            let doc = render(&loaded.content, width);
            if name == "empty.md" {
                assert!(doc.is_empty(), "empty.md must produce zero lines");
            } else {
                assert!(
                    !doc.is_empty(),
                    "non-empty fixture '{name}' rendered zero lines at width {width}"
                );
            }
        }
    }
}

#[test]
fn unicode_fixture_never_exceeds_viewport_width() {
    let loaded = load_file(&fixture_path("unicode_vietnamese.md")).expect("load unicode fixture");

    for width in [20_u16, 32, 48, 80] {
        let doc = render(&loaded.content, width);
        for line in doc.plain_lines() {
            let display_width = UnicodeWidthStr::width(line.as_str());
            assert!(
                display_width <= usize::from(width),
                "unicode_vietnamese.md exceeded width {width}: '{line}' (width {display_width})"
            );
        }
    }
}

#[test]
fn large_fixture_supports_full_navigation_and_renders_quickly() {
    let loaded = load_file(&fixture_path("large.md")).expect("load large fixture");

    let started = Instant::now();
    let mut app = App::new(loaded, 80, 24);
    let elapsed = started.elapsed();

    assert!(
        elapsed.as_millis() < 500,
        "rendering large.md took unexpectedly long: {elapsed:?}"
    );
    assert!(app.total_lines() > 80);
    assert_eq!(app.scroll_percent(), 0);

    app.update(Action::PageDown);
    assert!(app.scroll_offset() > 0);
    app.update(Action::HalfPageDown);
    app.update(Action::JumpBottom);
    assert_eq!(app.scroll_offset(), app.max_scroll());
    assert_eq!(app.scroll_percent(), 100);

    app.update(Action::Resize {
        width: 40,
        height: 12,
    });
    assert!(app.scroll_offset() <= app.max_scroll());

    app.update(Action::JumpTop);
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.scroll_percent(), 0);
}

#[test]
fn cli_binary_handles_every_fixture_cleanly() {
    for &name in ALL_FIXTURES {
        let path = fixture_path(name);
        let expected = load_file(&path).expect("load fixture").content;

        cargo_bin_cmd!("nody")
            .arg(&path)
            .assert()
            .success()
            .stdout(predicate::eq(expected))
            .stderr(predicate::str::is_empty());
    }
}
