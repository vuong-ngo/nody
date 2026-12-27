//! File: `src/markdown/mod.rs`
//! Description: Pure `CommonMark` + GFM Markdown renderer over `pulldown-cmark`,
//! transforming raw Markdown text into width-wrapped styled `ratatui` lines.

pub mod wrap;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use self::wrap::{spans_display_width, wrap_styled_spans};

/// A rendered Markdown document ready for terminal viewport display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    lines: Vec<Line<'static>>,
}

impl Document {
    /// Returns the rendered styled lines for `ratatui` widgets.
    pub fn lines(&self) -> &[Line<'static>] {
        &self.lines
    }

    /// Returns the total number of rendered lines after wrapping.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Returns `true` when the rendered document has no lines.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Extracts plain unstyled text for each rendered line (useful for assertions and search).
    pub fn plain_lines(&self) -> Vec<String> {
        self.lines
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect::<String>()
            })
            .collect()
    }
}

/// Renders Markdown `source` into a [`Document`] wrapped to `width` terminal columns.
///
/// Performs zero terminal or filesystem I/O. Passing `width == 0` disables word wrapping
/// while still applying all Markdown formatting.
pub fn render(source: &str, width: u16) -> Document {
    if source.trim().is_empty() {
        return Document { lines: Vec::new() };
    }

    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let parser = Parser::new_ext(source, options);
    let mut renderer = Renderer::new(usize::from(width));

    for event in parser {
        renderer.handle_event(event);
    }

    renderer.finish()
}

#[derive(Debug, Clone, Copy)]
enum ListKind {
    Unordered,
    Ordered(u64),
}

struct ActiveLink {
    dest_url: String,
    label_text: String,
}

struct Renderer {
    width: usize,
    lines: Vec<Line<'static>>,
    style_stack: Vec<Style>,
    inline_spans: Vec<Span<'static>>,
    heading_level: Option<HeadingLevel>,
    blockquote_depth: usize,
    list_stack: Vec<ListKind>,
    pending_list_marker: Option<String>,
    pending_task_marker: Option<bool>,
    in_code_block: bool,
    code_buffer: String,
    code_lang: Option<String>,
    active_link: Option<ActiveLink>,
}

impl Renderer {
    fn new(width: usize) -> Self {
        Self {
            width,
            lines: Vec::new(),
            style_stack: vec![Style::default()],
            inline_spans: Vec::new(),
            heading_level: None,
            blockquote_depth: 0,
            list_stack: Vec::new(),
            pending_list_marker: None,
            pending_task_marker: None,
            in_code_block: false,
            code_buffer: String::new(),
            code_lang: None,
            active_link: None,
        }
    }

    fn current_style(&self) -> Style {
        let mut style = self.style_stack.last().copied().unwrap_or_default();
        if self.blockquote_depth > 0 {
            style = style.add_modifier(Modifier::ITALIC);
        }
        style
    }

    fn push_style_modifier(&mut self, update: impl FnOnce(Style) -> Style) {
        let base = self.style_stack.last().copied().unwrap_or_default();
        self.style_stack.push(update(base));
    }

    fn pop_style(&mut self) {
        if self.style_stack.len() > 1 {
            self.style_stack.pop();
        }
    }

    fn push_blank_line_if_needed(&mut self) {
        if let Some(last) = self.lines.last()
            && !last.spans.is_empty()
        {
            self.lines.push(Line::default());
        }
    }

    fn handle_event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start_tag(tag),
            Event::End(tag_end) => self.end_tag(tag_end),
            Event::Text(text) => self.handle_text(&text),
            Event::Code(code) => self.handle_inline_code(&code),
            Event::SoftBreak => self.handle_soft_break(),
            Event::HardBreak => self.flush_inline_block(false),
            Event::Rule => self.handle_rule(),
            Event::TaskListMarker(checked) => self.pending_task_marker = Some(checked),
            Event::Html(html) | Event::InlineHtml(html) => self.handle_text(&html),
            _ => {}
        }
    }

    fn start_tag(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.push_blank_line_if_needed();
                self.heading_level = Some(level);
                let style = heading_style(level);
                self.push_style_modifier(|_| style);
            }
            Tag::Paragraph => {
                if self.list_stack.is_empty() {
                    self.push_blank_line_if_needed();
                }
            }
            Tag::BlockQuote(_) => {
                if self.blockquote_depth == 0 {
                    self.push_blank_line_if_needed();
                }
                self.blockquote_depth += 1;
            }
            Tag::CodeBlock(kind) => {
                self.flush_inline_block(true);
                self.push_blank_line_if_needed();
                self.in_code_block = true;
                self.code_buffer.clear();
                self.code_lang = match kind {
                    CodeBlockKind::Fenced(info) => {
                        let lang = info.split_whitespace().next().unwrap_or("");
                        (!lang.is_empty()).then(|| lang.to_owned())
                    }
                    CodeBlockKind::Indented => None,
                };
            }
            Tag::List(start_number) => {
                if self.list_stack.is_empty() {
                    self.push_blank_line_if_needed();
                } else {
                    self.flush_inline_block(true);
                }
                let kind = match start_number {
                    Some(n) => ListKind::Ordered(n),
                    None => ListKind::Unordered,
                };
                self.list_stack.push(kind);
            }
            Tag::Item => {
                self.flush_inline_block(true);
                let depth = self.list_stack.len().saturating_sub(1);
                let marker = match self.list_stack.last_mut() {
                    Some(ListKind::Ordered(num)) => {
                        let current = *num;
                        *num = num.saturating_add(1);
                        format!("{current}. ")
                    }
                    _ => match depth {
                        0 => "• ".to_owned(),
                        1 => "◦ ".to_owned(),
                        _ => "▪ ".to_owned(),
                    },
                };
                self.pending_list_marker = Some(marker);
                self.pending_task_marker = None;
            }
            Tag::Emphasis => self.push_style_modifier(|s| s.add_modifier(Modifier::ITALIC)),
            Tag::Strong => self.push_style_modifier(|s| s.add_modifier(Modifier::BOLD)),
            Tag::Strikethrough => {
                self.push_style_modifier(|s| s.add_modifier(Modifier::CROSSED_OUT));
            }
            Tag::Link { dest_url, .. } => {
                self.active_link = Some(ActiveLink {
                    dest_url: dest_url.into_string(),
                    label_text: String::new(),
                });
                self.push_style_modifier(|s| s.fg(Color::Blue).add_modifier(Modifier::UNDERLINED));
            }
            _ => {}
        }
    }

    fn end_tag(&mut self, tag_end: TagEnd) {
        match tag_end {
            TagEnd::Heading(_) => {
                self.flush_inline_block(false);
                self.heading_level = None;
                self.pop_style();
            }
            TagEnd::Paragraph => self.flush_inline_block(false),
            TagEnd::BlockQuote(_) => {
                self.flush_inline_block(true);
                self.blockquote_depth = self.blockquote_depth.saturating_sub(1);
            }
            TagEnd::CodeBlock => self.flush_code_block(),
            TagEnd::List(_) => {
                self.flush_inline_block(true);
                self.list_stack.pop();
            }
            TagEnd::Item => {
                self.flush_inline_block(true);
                self.pending_list_marker = None;
                self.pending_task_marker = None;
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => self.pop_style(),
            TagEnd::Link => {
                self.pop_style();
                if let Some(link) = self.active_link.take()
                    && !link.dest_url.is_empty()
                    && link.dest_url != link.label_text.trim()
                {
                    let hint = format!(" ({})", link.dest_url);
                    self.inline_spans
                        .push(Span::styled(hint, Style::default().fg(Color::DarkGray)));
                }
            }
            _ => {}
        }
    }

    fn handle_text(&mut self, text: &str) {
        if self.in_code_block {
            self.code_buffer.push_str(text);
            return;
        }
        if let Some(link) = self.active_link.as_mut() {
            link.label_text.push_str(text);
        }
        let style = self.current_style();
        self.inline_spans.push(Span::styled(text.to_owned(), style));
    }

    fn handle_inline_code(&mut self, code: &str) {
        if let Some(link) = self.active_link.as_mut() {
            link.label_text.push_str(code);
        }
        let style = self.current_style().fg(Color::Yellow);
        self.inline_spans
            .push(Span::styled(format!("`{code}`"), style));
    }

    fn handle_soft_break(&mut self) {
        if self.in_code_block {
            self.code_buffer.push('\n');
            return;
        }
        let style = self.current_style();
        self.inline_spans.push(Span::styled(" ".to_owned(), style));
    }

    fn handle_rule(&mut self) {
        self.flush_inline_block(true);
        self.push_blank_line_if_needed();
        let prefix = self.blockquote_prefix();
        let prefix_width = spans_display_width(&prefix);
        let rule_len = if self.width == 0 {
            40
        } else {
            self.width.saturating_sub(prefix_width).max(3)
        };
        let mut spans = prefix;
        spans.push(Span::styled(
            "─".repeat(rule_len),
            Style::default().fg(Color::DarkGray),
        ));
        self.lines.push(Line::from(spans));
    }

    fn flush_code_block(&mut self) {
        self.in_code_block = false;
        let base_prefix = self.blockquote_prefix();
        let indent = "  ".repeat(self.list_stack.len());

        if let Some(lang) = self.code_lang.take() {
            let mut header = base_prefix.clone();
            if !indent.is_empty() {
                header.push(Span::raw(indent.clone()));
            }
            header.push(Span::styled(
                format!("  [{lang}]"),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::DIM),
            ));
            self.lines.push(Line::from(header));
        }

        let content = self.code_buffer.trim_end_matches('\n');
        let code_lines: Vec<&str> = if content.is_empty() {
            vec![""]
        } else {
            content.split('\n').collect()
        };

        for raw_line in code_lines {
            let mut spans = base_prefix.clone();
            if !indent.is_empty() {
                spans.push(Span::raw(indent.clone()));
            }
            spans.push(Span::styled(
                "  │ ".to_owned(),
                Style::default().fg(Color::DarkGray),
            ));
            spans.push(Span::styled(
                raw_line.to_owned(),
                Style::default().fg(Color::Yellow),
            ));
            self.lines.push(Line::from(spans));
        }

        self.code_buffer.clear();
    }

    fn flush_inline_block(&mut self, skip_if_empty: bool) {
        if self.inline_spans.is_empty() && skip_if_empty && self.pending_task_marker.is_none() {
            return;
        }

        let spans = std::mem::take(&mut self.inline_spans);
        let (first_prefix, cont_prefix) = self.build_line_prefixes();

        let wrapped = wrap_styled_spans(&spans, &first_prefix, &cont_prefix, self.width);
        self.lines.extend(wrapped);
    }

    fn build_line_prefixes(&mut self) -> (Vec<Span<'static>>, Vec<Span<'static>>) {
        let mut first = self.blockquote_prefix();
        let mut cont = first.clone();

        if let Some(level) = self.heading_level {
            let hashes = format!("{} ", "#".repeat(heading_depth(level)));
            let style = heading_style(level);
            let pad = " ".repeat(UnicodeWidthStr::width(hashes.as_str()));
            first.push(Span::styled(hashes, style));
            cont.push(Span::raw(pad));
            return (first, cont);
        }

        if !self.list_stack.is_empty() {
            let depth = self.list_stack.len().saturating_sub(1);
            let indent = "  ".repeat(depth);
            if !indent.is_empty() {
                first.push(Span::raw(indent.clone()));
                cont.push(Span::raw(indent));
            }

            if let Some(checked) = self.pending_task_marker.take() {
                self.pending_list_marker = None;
                let (marker, color) = if checked {
                    ("[x] ", Color::Green)
                } else {
                    ("[ ] ", Color::Yellow)
                };
                first.push(Span::styled(
                    marker.to_owned(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
                cont.push(Span::raw("    ".to_owned()));
            } else if let Some(marker) = self.pending_list_marker.take() {
                let pad = " ".repeat(UnicodeWidthStr::width(marker.as_str()));
                first.push(Span::styled(marker, Style::default().fg(Color::Cyan)));
                cont.push(Span::raw(pad));
            } else {
                first.push(Span::raw("  ".to_owned()));
                cont.push(Span::raw("  ".to_owned()));
            }
        }

        (first, cont)
    }

    fn blockquote_prefix(&self) -> Vec<Span<'static>> {
        if self.blockquote_depth == 0 {
            return Vec::new();
        }
        vec![Span::styled(
            "│ ".repeat(self.blockquote_depth),
            Style::default().fg(Color::Cyan),
        )]
    }

    fn finish(mut self) -> Document {
        self.flush_inline_block(true);
        while matches!(self.lines.last(), Some(line) if line.spans.is_empty()) {
            self.lines.pop();
        }
        Document { lines: self.lines }
    }
}

fn heading_depth(level: HeadingLevel) -> usize {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn heading_style(level: HeadingLevel) -> Style {
    let color = match level {
        HeadingLevel::H1 => Color::Cyan,
        HeadingLevel::H2 => Color::Green,
        HeadingLevel::H3 => Color::Yellow,
        HeadingLevel::H4 => Color::Magenta,
        HeadingLevel::H5 => Color::Blue,
        HeadingLevel::H6 => Color::Gray,
    };
    Style::default().fg(color).add_modifier(Modifier::BOLD)
}
