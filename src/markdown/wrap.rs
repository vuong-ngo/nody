//! File: `src/markdown/wrap.rs`
//! Description: Unicode-width-aware word and character wrapping for styled
//! `ratatui::text::Span` sequences with separate first-line and continuation prefixes.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Wraps a sequence of styled `spans` into lines fitting within `max_width` terminal columns.
///
/// The first output line begins with `first_prefix`; subsequent wrapped lines begin with
/// `continuation_prefix`. Wide characters (CJK, emoji) and combining marks (Vietnamese)
/// are measured by terminal display width via `unicode-width`.
pub fn wrap_styled_spans(
    spans: &[Span<'static>],
    first_prefix: &[Span<'static>],
    continuation_prefix: &[Span<'static>],
    max_width: usize,
) -> Vec<Line<'static>> {
    let tokens = tokenize_spans(spans);
    if tokens.is_empty() {
        return vec![Line::from(first_prefix.to_vec())];
    }

    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut current_spans: Vec<Span<'static>> = first_prefix.to_vec();
    let mut current_width = spans_display_width(&current_spans);
    let mut has_content_on_line = false;

    for token in tokens {
        let token_width = UnicodeWidthStr::width(token.text.as_str());

        if token.is_whitespace {
            if !has_content_on_line {
                continue;
            }
            if max_width == 0 || current_width + token_width <= max_width {
                push_styled_text(&mut current_spans, &token.text, token.style);
                current_width += token_width;
            } else {
                lines.push(Line::from(current_spans));
                current_spans = continuation_prefix.to_vec();
                current_width = spans_display_width(&current_spans);
                has_content_on_line = false;
            }
            continue;
        }

        if max_width == 0 || current_width + token_width <= max_width {
            push_styled_text(&mut current_spans, &token.text, token.style);
            current_width += token_width;
            has_content_on_line = true;
            continue;
        }

        if has_content_on_line {
            trim_trailing_whitespace(&mut current_spans);
            lines.push(Line::from(current_spans));
            current_spans = continuation_prefix.to_vec();
            current_width = spans_display_width(&current_spans);
            has_content_on_line = false;
        }

        let cont_width = spans_display_width(continuation_prefix);
        let available = max_width.saturating_sub(current_width);
        if token_width <= available || max_width <= cont_width {
            push_styled_text(&mut current_spans, &token.text, token.style);
            current_width += token_width;
            has_content_on_line = true;
        } else {
            push_hard_wrapped_word(
                &token.text,
                token.style,
                continuation_prefix,
                max_width,
                &mut lines,
                &mut current_spans,
                &mut current_width,
                &mut has_content_on_line,
            );
        }
    }

    trim_trailing_whitespace(&mut current_spans);
    lines.push(Line::from(current_spans));
    lines
}

/// Returns the total terminal display width of a slice of styled spans.
pub fn spans_display_width(spans: &[Span<'_>]) -> usize {
    spans
        .iter()
        .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
        .sum()
}

struct StyledToken {
    text: String,
    style: Style,
    is_whitespace: bool,
}

fn tokenize_spans(spans: &[Span<'static>]) -> Vec<StyledToken> {
    let mut tokens = Vec::new();
    for span in spans {
        let mut buf = String::new();
        let mut current_ws: Option<bool> = None;

        for ch in span.content.chars() {
            let is_ws = ch.is_whitespace();
            match current_ws {
                Some(ws) if ws == is_ws => buf.push(ch),
                Some(ws) => {
                    tokens.push(StyledToken {
                        text: std::mem::take(&mut buf),
                        style: span.style,
                        is_whitespace: ws,
                    });
                    buf.push(ch);
                    current_ws = Some(is_ws);
                }
                None => {
                    buf.push(ch);
                    current_ws = Some(is_ws);
                }
            }
        }

        if let Some(ws) = current_ws {
            tokens.push(StyledToken {
                text: buf,
                style: span.style,
                is_whitespace: ws,
            });
        }
    }
    tokens
}

#[allow(clippy::too_many_arguments)]
fn push_hard_wrapped_word(
    word: &str,
    style: Style,
    continuation_prefix: &[Span<'static>],
    max_width: usize,
    lines: &mut Vec<Line<'static>>,
    current_spans: &mut Vec<Span<'static>>,
    current_width: &mut usize,
    has_content_on_line: &mut bool,
) {
    let mut chunk = String::new();

    for ch in word.chars() {
        let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if *current_width + ch_width > max_width && (*has_content_on_line || !chunk.is_empty()) {
            if !chunk.is_empty() {
                push_styled_text(current_spans, &chunk, style);
                chunk.clear();
            }
            lines.push(Line::from(std::mem::take(current_spans)));
            *current_spans = continuation_prefix.to_vec();
            *current_width = spans_display_width(current_spans);
            *has_content_on_line = false;
        }
        chunk.push(ch);
        *current_width += ch_width;
        *has_content_on_line = true;
    }

    if !chunk.is_empty() {
        push_styled_text(current_spans, &chunk, style);
    }
}

fn push_styled_text(spans: &mut Vec<Span<'static>>, text: &str, style: Style) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = spans.last_mut()
        && last.style == style
    {
        let mut merged = last.content.to_string();
        merged.push_str(text);
        last.content = merged.into();
        return;
    }
    spans.push(Span::styled(text.to_owned(), style));
}

fn trim_trailing_whitespace(spans: &mut Vec<Span<'static>>) {
    while let Some(last) = spans.last_mut() {
        let trimmed = last.content.trim_end_matches(char::is_whitespace);
        if trimmed.is_empty() {
            spans.pop();
        } else {
            if trimmed.len() != last.content.len() {
                last.content = trimmed.to_owned().into();
            }
            break;
        }
    }
}
