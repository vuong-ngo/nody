//! File: `tests/markdown.rs`
//! Description: Comprehensive tests for `nody::markdown::render` covering headings,
//! inline emphasis, lists, task lists, blockquotes, code blocks, rules, links, and Unicode wrap.

use nody::markdown::render;
use ratatui::style::{Color, Modifier};
use unicode_width::UnicodeWidthStr;

#[test]
fn empty_and_whitespace_documents_produce_zero_lines() {
    assert!(render("", 80).is_empty());
    assert!(render("   \n\n\t  \n", 80).is_empty());
    assert_eq!(render("", 80).line_count(), 0);
}

#[test]
fn renders_all_heading_levels_with_bold_styles_and_spacing() {
    let md = "# H1\n\n## H2\n\n### H3\n\n#### H4\n\n##### H5\n\n###### H6\n";
    let doc = render(md, 80);
    let plain = doc.plain_lines();

    assert!(plain.contains(&"# H1".to_owned()));
    assert!(plain.contains(&"## H2".to_owned()));
    assert!(plain.contains(&"### H3".to_owned()));
    assert!(plain.contains(&"#### H4".to_owned()));
    assert!(plain.contains(&"##### H5".to_owned()));
    assert!(plain.contains(&"###### H6".to_owned()));

    let h1_line = &doc.lines()[0];
    assert!(h1_line.spans[0].style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(h1_line.spans[0].style.fg, Some(Color::Cyan));
}

#[test]
fn applies_inline_bold_italic_strikethrough_and_code_styles() {
    let md = "Text **bold** *italic* ***both*** ~~gone~~ `code`\n";
    let doc = render(md, 80);
    assert_eq!(doc.line_count(), 1);

    let spans = &doc.lines()[0].spans;
    let find = |needle: &str| {
        spans
            .iter()
            .find(|s| s.content.contains(needle))
            .unwrap_or_else(|| panic!("expected span containing '{needle}' in {spans:?}"))
    };

    assert!(find("bold").style.add_modifier.contains(Modifier::BOLD));
    assert!(find("italic").style.add_modifier.contains(Modifier::ITALIC));
    let both = find("both").style.add_modifier;
    assert!(both.contains(Modifier::BOLD) && both.contains(Modifier::ITALIC));
    assert!(
        find("gone")
            .style
            .add_modifier
            .contains(Modifier::CROSSED_OUT)
    );
    assert_eq!(find("`code`").style.fg, Some(Color::Yellow));
}

#[test]
fn renders_nested_unordered_and_ordered_lists() {
    let md = "\
- Top A
  - Nested B
    - Deep C
- Top D

1. First
2. Second
";
    let doc = render(md, 80);
    let plain = doc.plain_lines();

    assert!(plain.contains(&"• Top A".to_owned()));
    assert!(plain.contains(&"  ◦ Nested B".to_owned()));
    assert!(plain.contains(&"    ▪ Deep C".to_owned()));
    assert!(plain.contains(&"• Top D".to_owned()));
    assert!(plain.contains(&"1. First".to_owned()));
    assert!(plain.contains(&"2. Second".to_owned()));
}

#[test]
fn renders_gfm_task_list_markers() {
    let md = "- [x] Done task\n- [ ] Pending task\n";
    let doc = render(md, 80);
    let plain = doc.plain_lines();

    assert_eq!(plain, vec!["[x] Done task", "[ ] Pending task"]);
    assert_eq!(doc.lines()[0].spans[0].style.fg, Some(Color::Green));
    assert_eq!(doc.lines()[1].spans[0].style.fg, Some(Color::Yellow));
}

#[test]
fn renders_single_and_nested_blockquotes_with_italic_style() {
    let md = "> Outer quote\n>> Inner quote\n";
    let doc = render(md, 80);
    let plain = doc.plain_lines();

    assert!(plain.iter().any(|l| l.starts_with("│ Outer quote")));
    assert!(plain.iter().any(|l| l.starts_with("│ │ Inner quote")));

    let outer = &doc.lines()[0];
    assert_eq!(outer.spans[0].style.fg, Some(Color::Cyan));
    assert!(outer.spans[1].style.add_modifier.contains(Modifier::ITALIC));
}

#[test]
fn renders_fenced_code_blocks_preserving_indentation_and_language() {
    let md = "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n";
    let doc = render(md, 80);
    let plain = doc.plain_lines();

    assert_eq!(
        plain,
        vec![
            "  [rust]",
            "  │ fn main() {",
            "  │     println!(\"hi\");",
            "  │ }",
        ]
    );
}

#[test]
fn renders_horizontal_rule_scaled_to_viewport_width() {
    let doc = render("Above\n\n---\n\nBelow\n", 20);
    let plain = doc.plain_lines();
    assert!(plain.contains(&"─".repeat(20)));
}

#[test]
fn renders_links_with_url_hint_when_different_from_label() {
    let md =
        "Visit [Rust](https://rust-lang.org) and [https://example.com](https://example.com).\n";
    let doc = render(md, 120);
    let line_text = &doc.plain_lines()[0];

    assert!(line_text.contains("Rust (https://rust-lang.org)"));
    assert!(line_text.contains("https://example.com."));
    assert!(!line_text.contains("(https://example.com)"));
}

#[test]
fn wraps_vietnamese_cjk_and_emoji_within_display_width() {
    let md = "Tiếng Việt có dấu rất dài cần xuống dòng chuẩn 🚀 日本語テスト\n";
    let width: u16 = 24;
    let doc = render(md, width);

    assert!(doc.line_count() >= 3);
    for line in doc.plain_lines() {
        assert!(
            UnicodeWidthStr::width(line.as_str()) <= usize::from(width),
            "line exceeded width {width}: '{line}' (width {})",
            UnicodeWidthStr::width(line.as_str())
        );
    }
}

#[test]
fn hard_wraps_unbroken_long_tokens_and_handles_zero_width_safely() {
    let long_token = "a".repeat(35);
    let wrapped = render(&long_token, 10);
    assert_eq!(wrapped.line_count(), 4);
    for line in wrapped.plain_lines() {
        assert!(UnicodeWidthStr::width(line.as_str()) <= 10);
    }

    // width == 0 disables wrapping without panicking.
    let unwrapped = render(&long_token, 0);
    assert_eq!(unwrapped.plain_lines(), vec![long_token]);
}

#[test]
fn handles_malformed_markdown_without_panicking() {
    let md = "# Unclosed **bold and *italic and `code\n\n> quote\n```unclosed\nlet x = 1;\n";
    let doc = render(md, 40);
    assert!(!doc.is_empty());
}
