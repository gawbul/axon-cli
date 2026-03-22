pub mod app;
mod markdown;
pub mod ui;

use crate::agent::orchestrator::Orchestrator;
use crate::agent::tui::app::{Action, App, ApprovalResponse, MessageRole};
use crossterm::{
    event::{Event, EventStream, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_stream::StreamExt;

pub async fn run() -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (tx, mut rx) = mpsc::unbounded_channel::<Action>();

    let orchestrator = match Orchestrator::new(tx.clone()).await {
        Ok(o) => Arc::new(o),
        Err(e) => {
            disable_raw_mode()?;
            execute!(std::io::stdout(), LeaveAlternateScreen)?;
            return Err(e);
        }
    };

    let mut app = App::new();
    let mut event_stream = EventStream::new();
    let status = orchestrator.status.clone();
    let statusline_fields = orchestrator.statusline_fields();

    loop {
        terminal.draw(|f| ui::render(f, &mut app, &status, &statusline_fields))?;

        tokio::select! {
            Some(action) = rx.recv() => {
                match action {
                    Action::SendMessage(msg) => {
                        app.push_message(MessageRole::User, msg.clone());
                        let tx_clone = tx.clone();
                        let orch_clone = orchestrator.clone();
                        tokio::spawn(async move {
                            if let Err(e) = orch_clone.run_task(&msg, Some(tx_clone.clone())).await {
                                tx_clone.send(Action::ShowError(e.to_string())).ok();
                            }
                        });
                    }
                    Action::AgentResponse(msg) => {
                        app.push_message(MessageRole::Agent, msg);
                    }
                    Action::SetStatus(status) => {
                        app.status = status;
                    }
                    Action::ShowError(err) => {
                        app.push_message(MessageRole::Error, err);
                        app.status = "Ready".to_string();
                    }
                    Action::ToolApproval { tool_name, args, response_tx } => {
                        app.pending_approval = Some(app::PendingApproval {
                            tool_name,
                            args,
                            response_tx: Some(response_tx),
                        });
                    }
                    Action::Exit => {
                        app.should_exit = true;
                    }
                }
            }
            Some(Ok(event)) = event_stream.next() => {
                match event {
                    Event::Key(key) => {
                        // Handle approval mode keypresses first
                        if app.pending_approval.is_some() {
                            match key.code {
                                KeyCode::Char('y') => {
                                    if let Some(mut approval) = app.pending_approval.take()
                                        && let Some(tx) = approval.response_tx.take()
                                    {
                                        tx.send(ApprovalResponse::Yes).ok();
                                    }
                                }
                                KeyCode::Char('a') => {
                                    if let Some(mut approval) = app.pending_approval.take()
                                        && let Some(tx) = approval.response_tx.take()
                                    {
                                        tx.send(ApprovalResponse::Always).ok();
                                    }
                                }
                                KeyCode::Char('n') => {
                                    if let Some(mut approval) = app.pending_approval.take()
                                        && let Some(tx) = approval.response_tx.take()
                                    {
                                        tx.send(ApprovalResponse::No).ok();
                                    }
                                }
                                _ => {} // Ignore other keys during approval
                            }
                            continue;
                        }

                        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                            app.should_exit = true;
                        } else {
                            match key.code {
                                KeyCode::Enter => {
                                    let content = app.input_text();
                                    let trimmed = content.trim();
                                    if !trimmed.is_empty() {
                                        match trimmed {
                                            "/exit" | "/quit" => {
                                                app.should_exit = true;
                                            }
                                            "/clear" => {
                                                app.messages.clear();
                                                app.scroll_offset = 0;
                                                app.input = tui_textarea::TextArea::default();
                                                app.input.set_placeholder_text("Ask Axon anything...");
                                            }
                                            "/help" => {
                                                let help_text = app::SLASH_COMMANDS
                                                    .iter()
                                                    .map(|cmd| format!("  {}  {}", cmd.name, cmd.description))
                                                    .collect::<Vec<_>>()
                                                    .join("\n");
                                                app.push_message(MessageRole::System, help_text);
                                                app.input = tui_textarea::TextArea::default();
                                                app.input.set_placeholder_text("Ask Axon anything...");
                                            }
                                            _ => {
                                                tx.send(Action::SendMessage(content)).ok();
                                                app.input = tui_textarea::TextArea::default();
                                                app.input.set_placeholder_text("Ask Axon anything...");
                                            }
                                        }
                                    }
                                }
                                KeyCode::Tab => {
                                    let matches = app.matching_commands();
                                    if matches.len() == 1 {
                                        let mut new_input = tui_textarea::TextArea::default();
                                        new_input.set_placeholder_text("Ask Axon anything...");
                                        new_input.insert_str(matches[0].name);
                                        app.input = new_input;
                                    }
                                }
                                KeyCode::Esc => {
                                    app.should_exit = true;
                                }
                                KeyCode::Up => {
                                    app.scroll_up();
                                }
                                KeyCode::Down => {
                                    app.scroll_down();
                                }
                                _ => {
                                    app.input.input(key);
                                }
                            }
                        }
                    }
                    Event::Resize(_, _) => {}
                    _ => {}
                }
            }
        }

        if app.should_exit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
