use pulldown_cmark::{Alignment, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

pub(super) struct MdColors {
    pub fg: Color,
    pub dim: Color,
    pub accent: Color,
    pub code_fg: Color,
    pub link: Color,
}

pub(super) fn markdown_to_lines(
    content: &str,
    colors: &MdColors,
    indent: usize,
) -> Vec<Line<'static>> {
    let mut renderer = MdRenderer::new(colors, indent);

    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let parser = Parser::new_ext(content, options);

    for event in parser {
        renderer.process(event);
    }

    renderer.finish()
}

struct ListInfo {
    ordered: bool,
    index: u64,
}

struct CellData {
    spans: Vec<Span<'static>>,
    width: usize,
}

struct TableState {
    alignments: Vec<Alignment>,
    header: Vec<CellData>,
    rows: Vec<Vec<CellData>>,
    current_row: Vec<CellData>,
    current_cell_spans: Vec<Span<'static>>,
    current_cell_text: String,
    in_header: bool,
}

struct MdRenderer<'a> {
    colors: &'a MdColors,
    pad: String,
    lines: Vec<Line<'static>>,
    spans: Vec<Span<'static>>,

    bold: bool,
    italic: bool,
    strikethrough: bool,
    heading_level: Option<HeadingLevel>,

    in_code_block: bool,
    code_block_lines: Vec<String>,
    code_block_current: String,

    blockquote_depth: usize,

    list_stack: Vec<ListInfo>,

    link_url: Option<String>,

    table: Option<TableState>,
}

impl<'a> MdRenderer<'a> {
    fn new(colors: &'a MdColors, indent: usize) -> Self {
        Self {
            colors,
            pad: " ".repeat(indent),
            lines: Vec::new(),
            spans: Vec::new(),
            bold: false,
            italic: false,
            strikethrough: false,
            heading_level: None,
            in_code_block: false,
            code_block_lines: Vec::new(),
            code_block_current: String::new(),
            blockquote_depth: 0,
            list_stack: Vec::new(),
            link_url: None,
            table: None,
        }
    }

    fn process(&mut self, event: Event) {
        if self.in_code_block {
            self.process_code_block(event);
            return;
        }

        if self.table.is_some() {
            self.process_table(event);
            return;
        }

        match event {
            Event::Start(tag) => self.start_tag(tag),
            Event::End(tag_end) => self.end_tag(tag_end),
            Event::Text(text) => self.push_styled_text(&text),
            Event::Code(code) => self.push_inline_code(&code),
            Event::SoftBreak => self.push_styled_text(" "),
            Event::HardBreak => self.flush_line(),
            Event::Rule => self.render_horizontal_rule(),
            Event::Html(html) => self.push_styled_text(&html),
            _ => {}
        }
    }

    fn start_tag(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.heading_level = Some(level);
            }
            Tag::CodeBlock(_kind) => {
                self.in_code_block = true;
                self.code_block_lines.clear();
                self.code_block_current.clear();
            }
            Tag::Emphasis => self.italic = true,
            Tag::Strong => self.bold = true,
            Tag::Strikethrough => self.strikethrough = true,
            Tag::BlockQuote(_) => {
                self.blockquote_depth += 1;
            }
            Tag::List(first_index) => {
                self.list_stack.push(ListInfo {
                    ordered: first_index.is_some(),
                    index: first_index.unwrap_or(0),
                });
            }
            Tag::Item => {
                self.render_list_marker();
            }
            Tag::Link { dest_url, .. } => {
                self.link_url = Some(dest_url.to_string());
            }
            Tag::Table(alignments) => {
                self.table = Some(TableState {
                    alignments,
                    header: Vec::new(),
                    rows: Vec::new(),
                    current_row: Vec::new(),
                    current_cell_spans: Vec::new(),
                    current_cell_text: String::new(),
                    in_header: false,
                });
            }
            Tag::Paragraph => {}
            _ => {}
        }
    }

    fn end_tag(&mut self, tag_end: TagEnd) {
        match tag_end {
            TagEnd::Paragraph => {
                self.flush_line();
                self.lines.push(Line::from(""));
            }
            TagEnd::Heading(_level) => {
                self.flush_heading_line();
                self.heading_level = None;
            }
            TagEnd::Emphasis => self.italic = false,
            TagEnd::Strong => self.bold = false,
            TagEnd::Strikethrough => self.strikethrough = false,
            TagEnd::BlockQuote(_) => {
                self.blockquote_depth = self.blockquote_depth.saturating_sub(1);
            }
            TagEnd::List(_) => {
                self.list_stack.pop();
                if self.list_stack.is_empty() {
                    self.lines.push(Line::from(""));
                }
            }
            TagEnd::Item => {
                self.flush_line();
            }
            TagEnd::Link => {
                if let Some(url) = self.link_url.take() {
                    self.spans.push(Span::styled(
                        format!(" ({url})"),
                        Style::default().fg(self.colors.dim),
                    ));
                }
            }
            _ => {}
        }
    }

    fn process_code_block(&mut self, event: Event) {
        match event {
            Event::Text(text) => {
                for ch in text.chars() {
                    if ch == '\n' {
                        self.code_block_lines
                            .push(std::mem::take(&mut self.code_block_current));
                    } else {
                        self.code_block_current.push(ch);
                    }
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if !self.code_block_current.is_empty() {
                    self.code_block_lines
                        .push(std::mem::take(&mut self.code_block_current));
                }
                self.render_code_block();
                self.in_code_block = false;
            }
            _ => {}
        }
    }

    fn process_table(&mut self, event: Event) {
        // Handle table end separately to avoid borrow conflicts
        if matches!(event, Event::End(TagEnd::Table)) {
            self.render_table();
            return;
        }

        // Cache colors before borrowing self.table mutably
        let accent = self.colors.accent;
        let fg = self.colors.fg;
        let code_fg = self.colors.code_fg;

        let table = self.table.as_mut().unwrap();
        match event {
            Event::Start(Tag::TableHead) => {
                table.in_header = true;
                table.current_row.clear();
            }
            Event::End(TagEnd::TableHead) => {
                table.in_header = false;
                table.header = std::mem::take(&mut table.current_row);
            }
            Event::Start(Tag::TableRow) => {
                table.current_row.clear();
            }
            Event::End(TagEnd::TableRow) => {
                let row = std::mem::take(&mut table.current_row);
                table.rows.push(row);
            }
            Event::Start(Tag::TableCell) => {
                table.current_cell_spans.clear();
                table.current_cell_text.clear();
            }
            Event::End(TagEnd::TableCell) => {
                let spans = std::mem::take(&mut table.current_cell_spans);
                let width = table.current_cell_text.len();
                table.current_row.push(CellData { spans, width });
            }
            Event::Text(text) => {
                let style = if table.in_header {
                    Style::default().fg(accent).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(fg)
                };
                table.current_cell_text.push_str(&text);
                table
                    .current_cell_spans
                    .push(Span::styled(text.to_string(), style));
            }
            Event::Code(code) => {
                table.current_cell_text.push_str(&code);
                table
                    .current_cell_spans
                    .push(Span::styled(code.to_string(), Style::default().fg(code_fg)));
            }
            _ => {}
        }
    }

    fn push_styled_text(&mut self, text: &str) {
        let style = self.current_text_style();
        self.spans.push(Span::styled(text.to_string(), style));
    }

    fn push_inline_code(&mut self, code: &str) {
        self.spans.push(Span::styled(
            format!("`{code}`"),
            Style::default().fg(self.colors.code_fg),
        ));
    }

    fn current_text_style(&self) -> Style {
        let mut style = Style::default().fg(self.colors.fg);

        if self.link_url.is_some() {
            style = style
                .fg(self.colors.link)
                .add_modifier(Modifier::UNDERLINED);
        }

        if self.bold || self.heading_level.is_some() {
            style = style.add_modifier(Modifier::BOLD);
        }
        if self.italic || self.blockquote_depth > 0 {
            style = style.add_modifier(Modifier::ITALIC);
        }
        if self.strikethrough {
            style = style.add_modifier(Modifier::CROSSED_OUT);
        }
        if self.heading_level.is_some() {
            style = style.fg(self.colors.accent);
        }

        style
    }

    fn line_prefix(&self) -> Vec<Span<'static>> {
        let mut prefix = vec![Span::raw(self.pad.clone())];

        for _ in 0..self.blockquote_depth {
            prefix.push(Span::styled("│ ", Style::default().fg(self.colors.dim)));
        }

        prefix
    }

    fn flush_line(&mut self) {
        let mut line_spans = self.line_prefix();
        line_spans.append(&mut self.spans);
        self.lines.push(Line::from(line_spans));
    }

    fn flush_heading_line(&mut self) {
        let level = self.heading_level.unwrap_or(HeadingLevel::H1);
        let marker = match level {
            HeadingLevel::H1 => "# ",
            HeadingLevel::H2 => "## ",
            HeadingLevel::H3 => "### ",
            HeadingLevel::H4 => "#### ",
            HeadingLevel::H5 => "##### ",
            HeadingLevel::H6 => "###### ",
        };

        let mut line_spans = self.line_prefix();
        line_spans.push(Span::styled(
            marker,
            Style::default()
                .fg(self.colors.dim)
                .add_modifier(Modifier::BOLD),
        ));
        line_spans.append(&mut self.spans);
        self.lines.push(Line::from(line_spans));
        self.lines.push(Line::from(""));
    }

    fn render_list_marker(&mut self) {
        let depth = self.list_stack.len().saturating_sub(1);
        let indent = "  ".repeat(depth);
        let prefix = self.line_prefix();
        let dim = self.colors.dim;

        if let Some(info) = self.list_stack.last_mut() {
            let mut all = prefix;
            if info.ordered {
                info.index += 1;
                all.push(Span::styled(
                    format!("{indent}{}. ", info.index),
                    Style::default().fg(dim),
                ));
            } else {
                all.push(Span::styled(
                    format!("{indent}• "),
                    Style::default().fg(dim),
                ));
            }
            self.spans.splice(0..0, all);
        }
    }

    fn render_code_block(&mut self) {
        let border_style = Style::default().fg(self.colors.dim);
        let code_style = Style::default().fg(self.colors.code_fg);

        let mut prefix = self.line_prefix();
        prefix.push(Span::styled("┌─", border_style));
        self.lines.push(Line::from(prefix));

        for line in &self.code_block_lines {
            let mut spans = self.line_prefix();
            spans.push(Span::styled("│ ", border_style));
            spans.push(Span::styled(line.clone(), code_style));
            self.lines.push(Line::from(spans));
        }

        let mut suffix = self.line_prefix();
        suffix.push(Span::styled("└─", border_style));
        self.lines.push(Line::from(suffix));
        self.lines.push(Line::from(""));

        self.code_block_lines.clear();
    }

    fn render_horizontal_rule(&mut self) {
        let mut spans = self.line_prefix();
        spans.push(Span::styled(
            "─".repeat(40),
            Style::default().fg(self.colors.dim),
        ));
        self.lines.push(Line::from(spans));
        self.lines.push(Line::from(""));
    }

    fn render_table(&mut self) {
        // Take the table out of self to avoid borrow conflicts
        let table = self.table.take().unwrap();
        let num_cols = table.alignments.len();

        // Calculate column widths
        let mut col_widths = vec![0usize; num_cols];
        for (i, cell) in table.header.iter().enumerate() {
            if i < num_cols {
                col_widths[i] = col_widths[i].max(cell.width);
            }
        }
        for row in &table.rows {
            for (i, cell) in row.iter().enumerate() {
                if i < num_cols {
                    col_widths[i] = col_widths[i].max(cell.width);
                }
            }
        }

        let border_style = Style::default().fg(self.colors.dim);

        // Render header
        self.render_table_row(&table.header, &col_widths, &table.alignments, border_style);

        // Separator
        let mut sep_spans = self.line_prefix();
        sep_spans.push(Span::styled("├", border_style));
        for (i, &w) in col_widths.iter().enumerate() {
            sep_spans.push(Span::styled("─".repeat(w + 2), border_style));
            if i < num_cols - 1 {
                sep_spans.push(Span::styled("┼", border_style));
            }
        }
        sep_spans.push(Span::styled("┤", border_style));
        self.lines.push(Line::from(sep_spans));

        // Rows
        for row in &table.rows {
            self.render_table_row(row, &col_widths, &table.alignments, border_style);
        }

        self.lines.push(Line::from(""));

        // Put the (now consumed) table back as None is already set by take()
    }

    fn render_table_row(
        &mut self,
        cells: &[CellData],
        col_widths: &[usize],
        alignments: &[Alignment],
        border_style: Style,
    ) {
        let mut row_spans = self.line_prefix();
        row_spans.push(Span::styled("│", border_style));

        for (i, width) in col_widths.iter().enumerate() {
            let cell = cells.get(i);
            let cell_width = cell.map_or(0, |c| c.width);
            let padding = width.saturating_sub(cell_width);

            let align = alignments.get(i).copied().unwrap_or(Alignment::None);
            let (pad_left, pad_right) = match align {
                Alignment::Center => (padding / 2, padding - padding / 2),
                Alignment::Right => (padding, 0),
                _ => (0, padding),
            };

            row_spans.push(Span::raw(format!(" {}", " ".repeat(pad_left))));
            if let Some(cell) = cell {
                row_spans.extend(cell.spans.iter().cloned());
            }
            row_spans.push(Span::raw(format!("{} ", " ".repeat(pad_right))));
            row_spans.push(Span::styled("│", border_style));
        }

        self.lines.push(Line::from(row_spans));
    }

    fn finish(mut self) -> Vec<Line<'static>> {
        if !self.spans.is_empty() {
            self.flush_line();
        }
        // Remove trailing empty lines
        while self.lines.last().is_some_and(|l| {
            l.spans.is_empty() || l.spans.iter().all(|s| s.content.trim().is_empty())
        }) {
            self.lines.pop();
        }
        self.lines
    }
}
