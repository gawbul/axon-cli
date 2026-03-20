pub mod app;
mod markdown;
pub mod ui;

use crate::agent::orchestrator::Orchestrator;
use crate::agent::tui::app::{Action, App, MessageRole};
use crossterm::{
    event::{Event, EventStream, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_stream::StreamExt;

pub async fn run(orchestrator: Arc<Orchestrator>) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (tx, mut rx) = mpsc::unbounded_channel::<Action>();
    let mut app = App::new();
    let mut event_stream = EventStream::new();

    loop {
        terminal.draw(|f| ui::render(f, &mut app))?;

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
                    Action::Exit => {
                        app.should_exit = true;
                    }
                }
            }
            Some(Ok(event)) = event_stream.next() => {
                match event {
                    Event::Key(key) => {
                        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                            app.should_exit = true;
                        } else {
                            match key.code {
                                KeyCode::Enter => {
                                    let content = app.input.lines().join("\n");
                                    let trimmed = content.trim();
                                    if !trimmed.is_empty() {
                                        if trimmed == "/exit" || trimmed == "/quit" {
                                            app.should_exit = true;
                                        } else {
                                            tx.send(Action::SendMessage(content)).ok();
                                            app.input = tui_textarea::TextArea::default();
                                            app.input.set_placeholder_text("Ask Axon anything...");
                                        }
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
