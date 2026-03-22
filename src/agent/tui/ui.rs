use crate::agent::status::StatusInfo;
use crate::agent::tui::app::{App, MessageRole, SlashCommand};
use crate::agent::tui::markdown::{MdColors, markdown_to_lines};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
};
use std::sync::{Arc, Mutex};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const MASCOT: &str = r#"  ▄▀█████▀▄
  █ ◠   ◠ █
  █  ╰─╯  █
  ▀▄█████▄▀
    ▐▓▓▓▌
    ▀▀ ▀▀"#;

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

pub fn render(
    f: &mut Frame,
    app: &mut App,
    status: &Arc<Mutex<StatusInfo>>,
    statusline_fields: &[String],
) {
    let t = Theme::new();

    // Background fill
    let bg_block = Block::default().style(Style::default().bg(t.bg));
    f.render_widget(bg_block, f.area());

    let has_approval = app.pending_approval.is_some();
    let commands = app.matching_commands();
    let show_commands = !commands.is_empty() && !has_approval;
    let cmd_height = if show_commands {
        (commands.len() as u16).min(10) + 2 // +2 for border
    } else {
        0
    };

    // Approval modal needs 6 lines (border + tool name + args + blank + options + border)
    let input_height: u16 = if has_approval { 6 } else { 3 };

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(if show_commands {
            vec![
                Constraint::Length(1),            // Header
                Constraint::Min(1),               // Content
                Constraint::Length(input_height), // Input or approval
                Constraint::Length(cmd_height),   // Command list
                Constraint::Length(1),            // Statusline
                Constraint::Length(1),            // Footer
            ]
        } else {
            vec![
                Constraint::Length(1),            // Header
                Constraint::Min(1),               // Content
                Constraint::Length(input_height), // Input or approval
                Constraint::Length(1),            // Statusline
                Constraint::Length(1),            // Footer
            ]
        })
        .split(f.area());

    render_header(f, layout[0], &t);

    if app.show_welcome {
        render_welcome(f, layout[1], &t);
    } else {
        render_messages(f, app, layout[1], &t);
    }

    if has_approval {
        render_approval(f, app, layout[2], &t);
    } else {
        render_input(f, app, layout[2], &t);
    }

    if show_commands {
        render_command_list(f, layout[3], &t, &commands);
        render_statusline(f, layout[4], &t, status, statusline_fields);
        render_footer(f, app, layout[5], &t);
    } else {
        render_statusline(f, layout[3], &t, status, statusline_fields);
        render_footer(f, app, layout[4], &t);
    }
}

fn render_header(f: &mut Frame, area: Rect, t: &Theme) {
    let fill_width = (area.width as usize).saturating_sub(12 + VERSION.len()) / 2;
    let header = Paragraph::new(Line::from(vec![
        Span::styled("─── ", Style::default().fg(t.dim)),
        Span::styled(
            "Axon",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" v{VERSION}"), Style::default().fg(t.dim)),
        Span::styled(" ─".repeat(fill_width), Style::default().fg(t.border)),
    ]))
    .style(Style::default().bg(t.bg));
    f.render_widget(header, area);
}

fn render_welcome(f: &mut Frame, area: Rect, t: &Theme) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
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
        Span::styled(
            "Axon",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        ),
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
                    Span::styled(
                        "❯ ",
                        Style::default().fg(t.user).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        &msg.content,
                        Style::default().fg(t.fg).add_modifier(Modifier::BOLD),
                    ),
                ]));
            }
            MessageRole::Agent => {
                lines.push(Line::from(vec![
                    Span::styled("● ", Style::default().fg(t.agent)),
                    Span::styled(
                        "Axon",
                        Style::default().fg(t.agent).add_modifier(Modifier::BOLD),
                    ),
                ]));
                let md_colors = MdColors {
                    fg: t.fg,
                    dim: t.dim,
                    accent: t.accent,
                    code_fg: Color::Rgb(230, 180, 80),
                    link: t.accent,
                };
                let md_lines = markdown_to_lines(&msg.content, &md_colors, 2);
                lines.extend(md_lines);
            }
            MessageRole::System => {
                lines.push(Line::from(vec![
                    Span::styled("ℹ ", Style::default().fg(t.dim)),
                    Span::styled(
                        &msg.content,
                        Style::default().fg(t.dim).add_modifier(Modifier::ITALIC),
                    ),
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
    app.input
        .set_style(Style::default().bg(t.bg).fg(Color::Rgb(220, 220, 230)));
    f.render_widget(&app.input, area);
}

fn render_statusline(
    f: &mut Frame,
    area: Rect,
    t: &Theme,
    status: &Arc<Mutex<StatusInfo>>,
    fields: &[String],
) {
    let info = status.lock().unwrap().clone();
    let sep = Span::styled("  │  ", Style::default().fg(t.border));

    let mut spans: Vec<Span> = vec![Span::raw(" ")];
    let mut first = true;

    for field in fields {
        if !first {
            spans.push(sep.clone());
        }
        first = false;

        match field.as_str() {
            "model" => {
                spans.push(Span::styled("model: ", Style::default().fg(t.dim)));
                spans.push(Span::styled(
                    info.model.clone(),
                    Style::default().fg(t.accent),
                ));
            }
            "context" => {
                let ctx_used = info.total_tokens;
                let ctx_total = info.context_window;
                spans.push(Span::styled("ctx: ", Style::default().fg(t.dim)));
                if ctx_total > 0 {
                    spans.push(Span::styled(
                        format!("{ctx_used}/{ctx_total}"),
                        Style::default().fg(t.fg),
                    ));
                } else {
                    spans.push(Span::styled(
                        format!("{ctx_used}"),
                        Style::default().fg(t.fg),
                    ));
                }
            }
            "tokens" => {
                spans.push(Span::styled("tokens: ", Style::default().fg(t.dim)));
                spans.push(Span::styled(
                    format!("{}↑ {}↓", info.input_tokens, info.output_tokens),
                    Style::default().fg(t.fg),
                ));
            }
            "tps" => {
                spans.push(Span::styled("speed: ", Style::default().fg(t.dim)));
                if info.tokens_per_second > 0.0 {
                    spans.push(Span::styled(
                        format!("{:.1} t/s", info.tokens_per_second),
                        Style::default().fg(t.fg),
                    ));
                } else {
                    spans.push(Span::styled("—", Style::default().fg(t.dim)));
                }
            }
            _ => {
                spans.push(Span::styled(
                    format!("{field}: ?"),
                    Style::default().fg(t.dim),
                ));
            }
        }
    }

    let statusline = Paragraph::new(Line::from(spans)).style(Style::default().bg(t.bar_bg));
    f.render_widget(statusline, area);
}

fn render_approval(f: &mut Frame, app: &App, area: Rect, t: &Theme) {
    let approval = match &app.pending_approval {
        Some(a) => a,
        None => return,
    };

    // Truncate args to fit in the box
    let max_args_len = area.width.saturating_sub(6) as usize;
    let args_display = if approval.args.len() > max_args_len {
        format!("{}...", &approval.args[..max_args_len.saturating_sub(3)])
    } else {
        approval.args.clone()
    };

    let lines = vec![
        Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(
                &approval.tool_name,
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            format!("  {args_display}"),
            Style::default().fg(t.dim),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [", Style::default().fg(t.dim)),
            Span::styled(
                "y",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("] allow  [", Style::default().fg(t.dim)),
            Span::styled(
                "a",
                Style::default().fg(t.agent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("] always  [", Style::default().fg(t.dim)),
            Span::styled(
                "n",
                Style::default().fg(t.error).add_modifier(Modifier::BOLD),
            ),
            Span::styled("] deny", Style::default().fg(t.dim)),
        ]),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(200, 160, 60)))
        .title(Span::styled(
            " Tool Call ",
            Style::default()
                .fg(Color::Rgb(200, 160, 60))
                .add_modifier(Modifier::BOLD),
        ))
        .style(Style::default().bg(t.bg));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

fn render_command_list(f: &mut Frame, area: Rect, t: &Theme, commands: &[&SlashCommand]) {
    let mut lines: Vec<Line> = Vec::new();

    for cmd in commands.iter().take(10) {
        lines.push(Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(
                cmd.name,
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  ", Style::default()),
            Span::styled(cmd.description, Style::default().fg(t.dim)),
        ]));
    }

    let list = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(t.border))
            .style(Style::default().bg(t.bar_bg)),
    );
    f.render_widget(list, area);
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
        Span::styled(
            format!(" {indicator} "),
            Style::default().fg(indicator_color),
        ),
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
