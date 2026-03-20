use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
    Frame,
};
use crate::agent::tui::app::{App, MessageRole};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const MASCOT: &str = r#" ╭───────╮
 │ ◖ ▫ ◗ │
 │  ╰─╯  │
 ╰┬─────┬╯
  │ ╱╲╱╲│
  ╰─────╯"#;

struct Theme {
    bg: Color,
    fg: Color,
    dim: Color,
    accent: Color,
    user: Color,
    agent: Color,
    error: Color,
    border: Color,
    bar_bg: Color,
}

impl Theme {
    fn new() -> Self {
        Self {
            bg: Color::Rgb(30, 30, 40),
            fg: Color::Rgb(200, 200, 210),
            dim: Color::Rgb(100, 100, 120),
            accent: Color::Rgb(100, 180, 255),
            user: Color::Rgb(180, 140, 255),
            agent: Color::Rgb(80, 200, 160),
            error: Color::Rgb(240, 80, 80),
            border: Color::Rgb(50, 50, 65),
            bar_bg: Color::Rgb(25, 25, 35),
        }
    }
}

pub fn render(f: &mut Frame, app: &mut App) {
    let t = Theme::new();

    // Background fill
    let bg_block = Block::default().style(Style::default().bg(t.bg));
    f.render_widget(bg_block, f.area());

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Header
            Constraint::Min(1),   // Content (welcome or messages)
            Constraint::Length(3), // Input
            Constraint::Length(1), // Footer
        ])
        .split(f.area());

    render_header(f, layout[0], &t);

    if app.show_welcome {
        render_welcome(f, layout[1], &t);
    } else {
        render_messages(f, app, layout[1], &t);
    }

    render_input(f, app, layout[2], &t);
    render_footer(f, app, layout[3], &t);
}

fn render_header(f: &mut Frame, area: Rect, t: &Theme) {
    let fill_width = (area.width as usize).saturating_sub(12 + VERSION.len()) / 2;
    let header = Paragraph::new(Line::from(vec![
        Span::styled("─── ", Style::default().fg(t.dim)),
        Span::styled("Axon", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" v{VERSION}"), Style::default().fg(t.dim)),
        Span::styled(" ─".repeat(fill_width), Style::default().fg(t.border)),
    ]))
    .style(Style::default().bg(t.bg));
    f.render_widget(header, area);
}

fn render_welcome(f: &mut Frame, area: Rect, t: &Theme) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(55),
            Constraint::Percentage(45),
        ])
        .margin(1)
        .split(area);

    // Left side: mascot + welcome text
    let cwd = std::env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    let project_name = std::env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "unknown".to_string());

    let mut left_lines: Vec<Line> = Vec::new();

    for line in MASCOT.lines() {
        left_lines.push(Line::from(Span::styled(
            format!("  {line}"),
            Style::default().fg(t.accent),
        )));
    }
    left_lines.push(Line::from(""));
    left_lines.push(Line::from(vec![
        Span::styled("  Welcome to ", Style::default().fg(t.fg)),
        Span::styled("Axon", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        Span::styled("!", Style::default().fg(t.fg)),
    ]));
    left_lines.push(Line::from(""));
    left_lines.push(Line::from(Span::styled(
        format!("  Project:   {project_name}"),
        Style::default().fg(t.dim),
    )));
    left_lines.push(Line::from(Span::styled(
        format!("  Directory: {cwd}"),
        Style::default().fg(t.dim),
    )));

    let left = Paragraph::new(left_lines).style(Style::default().bg(t.bg));
    f.render_widget(left, chunks[0]);

    // Right side: quick start panel
    let info_lines = vec![
        Line::from(Span::styled(
            " Quick Start",
            Style::default().fg(t.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Type a message", Style::default().fg(t.fg)),
            Span::styled(" and press ", Style::default().fg(t.dim)),
            Span::styled("Enter", Style::default().fg(t.accent)),
        ]),
        Line::from(Span::styled(
            "  to start working with Axon.",
            Style::default().fg(t.fg),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Commands: ", Style::default().fg(t.dim)),
            Span::styled("/exit", Style::default().fg(t.accent)),
            Span::styled(", ", Style::default().fg(t.dim)),
            Span::styled("/quit", Style::default().fg(t.accent)),
        ]),
        Line::from(vec![
            Span::styled("  Quit:     ", Style::default().fg(t.dim)),
            Span::styled("Esc", Style::default().fg(t.accent)),
            Span::styled(" or ", Style::default().fg(t.dim)),
            Span::styled("Ctrl+C", Style::default().fg(t.accent)),
        ]),
    ];

    let info_panel = Paragraph::new(info_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(t.border))
                .padding(Padding::new(1, 1, 1, 0)),
        )
        .style(Style::default().bg(t.bg));
    f.render_widget(info_panel, chunks[1]);
}

fn render_messages(f: &mut Frame, app: &mut App, area: Rect, t: &Theme) {
    let inner = Block::default()
        .padding(Padding::new(2, 2, 1, 0))
        .style(Style::default().bg(t.bg));
    let content_area = inner.inner(area);
    f.render_widget(inner, area);

    let mut lines: Vec<Line> = Vec::new();

    for msg in &app.messages {
        match msg.role {
            MessageRole::User => {
                lines.push(Line::from(vec![
                    Span::styled("❯ ", Style::default().fg(t.user).add_modifier(Modifier::BOLD)),
                    Span::styled(&msg.content, Style::default().fg(t.fg).add_modifier(Modifier::BOLD)),
                ]));
            }
            MessageRole::Agent => {
                lines.push(Line::from(vec![
                    Span::styled("● ", Style::default().fg(t.agent)),
                    Span::styled("Axon", Style::default().fg(t.agent).add_modifier(Modifier::BOLD)),
                ]));
                for content_line in msg.content.lines() {
                    lines.push(style_markdown_line(content_line, t));
                }
            }
            MessageRole::System => {
                lines.push(Line::from(vec![
                    Span::styled("ℹ ", Style::default().fg(t.dim)),
                    Span::styled(&msg.content, Style::default().fg(t.dim).add_modifier(Modifier::ITALIC)),
                ]));
            }
            MessageRole::Error => {
                lines.push(Line::from(vec![
                    Span::styled("✖ ", Style::default().fg(t.error)),
                    Span::styled(&msg.content, Style::default().fg(t.error)),
                ]));
            }
        }
        lines.push(Line::from("")); // separator
    }

    let total_lines = lines.len() as u16;
    let visible = content_area.height;
    let max_scroll = total_lines.saturating_sub(visible);
    if app.scroll_offset > max_scroll {
        app.scroll_offset = max_scroll;
    }

    let paragraph = Paragraph::new(lines)
        .scroll((app.scroll_offset, 0))
        .wrap(Wrap { trim: false });
    f.render_widget(paragraph, content_area);
}

fn style_markdown_line(line: &str, t: &Theme) -> Line<'static> {
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    let pad = " ".repeat(indent + 2);

    if let Some(header) = trimmed.strip_prefix("# ") {
        Line::from(vec![
            Span::raw(pad),
            Span::styled(header.to_string(), Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        ])
    } else if let Some(header) = trimmed.strip_prefix("## ") {
        Line::from(vec![
            Span::raw(pad),
            Span::styled(header.to_string(), Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
        ])
    } else if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
        Line::from(vec![
            Span::raw(pad),
            Span::styled("• ", Style::default().fg(t.dim)),
            Span::styled(item.to_string(), Style::default().fg(t.fg)),
        ])
    } else if trimmed.starts_with("```") {
        Line::from(Span::styled(format!("{pad}{trimmed}"), Style::default().fg(t.dim)))
    } else if trimmed.is_empty() {
        Line::from("")
    } else {
        Line::from(Span::styled(format!("{pad}{trimmed}"), Style::default().fg(t.fg)))
    }
}

fn render_input(f: &mut Frame, app: &mut App, area: Rect, t: &Theme) {
    let border_color = match app.status.as_str() {
        "Ready" => t.border,
        _ => t.accent,
    };

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::horizontal(1))
        .title(Span::styled(" > ", Style::default().fg(t.dim)))
        .style(Style::default().bg(t.bg));

    app.input.set_block(input_block);
    app.input.set_cursor_line_style(Style::default().bg(t.bg));
    app.input.set_style(Style::default().bg(t.bg).fg(Color::Rgb(220, 220, 230)));
    f.render_widget(&app.input, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect, t: &Theme) {
    let (indicator, indicator_color) = match app.status.as_str() {
        "Ready" => ("●", Color::Rgb(80, 200, 120)),
        "Error" => ("●", t.error),
        _ => ("◉", t.accent),
    };

    let status_text = match app.status.as_str() {
        "Ready" => "ready",
        s => s,
    };

    let spacer_width = (area.width as usize).saturating_sub(40);
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(format!(" {indicator} "), Style::default().fg(indicator_color)),
        Span::styled(status_text, Style::default().fg(t.dim)),
        Span::styled("  │  ", Style::default().fg(t.border)),
        Span::styled("/exit to quit", Style::default().fg(t.dim)),
        Span::raw(" ".repeat(spacer_width)),
        Span::styled("Esc", Style::default().fg(t.accent)),
        Span::styled(" quit  ", Style::default().fg(t.dim)),
    ]))
    .style(Style::default().bg(t.bar_bg));
    f.render_widget(footer, area);
}
