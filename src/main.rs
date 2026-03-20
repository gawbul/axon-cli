use axon_cli::agent::orchestrator::Orchestrator;
use axon_cli::agent::tui;
use axon_cli::cli::{Cli, Commands};
use clap::Parser;
use std::sync::Arc;
use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Init) => {
            // Non-TUI mode: log to stdout
            let subscriber = FmtSubscriber::builder()
                .with_max_level(Level::INFO)
                .finish();
            tracing::subscriber::set_global_default(subscriber)?;

            info!("Initializing axon project...");
            // TODO: Implement init logic
        }
        Some(Commands::Run { task }) => {
            // Non-TUI mode: log to stdout
            let subscriber = FmtSubscriber::builder()
                .with_max_level(Level::INFO)
                .finish();
            tracing::subscriber::set_global_default(subscriber)?;

            let orchestrator = match Orchestrator::new() {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            };
            let response = orchestrator.run_task(&task, None).await?;
            println!("{}", response);
        }
        Some(Commands::Chat) | None => {
            // TUI mode: log to file to avoid corrupting terminal output
            let log_dir = std::path::Path::new(".axon").join("logs");
            std::fs::create_dir_all(&log_dir)?;
            let file_appender = tracing_appender::rolling::daily(&log_dir, "axon.log");
            let subscriber = FmtSubscriber::builder()
                .with_max_level(Level::INFO)
                .with_writer(file_appender)
                .with_ansi(false)
                .finish();
            tracing::subscriber::set_global_default(subscriber)?;

            let orchestrator = match Orchestrator::new() {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            };
            tui::run(Arc::new(orchestrator)).await?;
        }
    }

    Ok(())
}
