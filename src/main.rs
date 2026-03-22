use axon_cli::agent::orchestrator::Orchestrator;
use axon_cli::agent::tui;
use axon_cli::agent::tui::app::Action;
use axon_cli::cli::{Cli, Commands};
use clap::Parser;
use tokio::sync::mpsc;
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

            // Create a dummy channel for non-TUI mode (approvals auto-drain)
            let (tx, _rx) = mpsc::unbounded_channel::<Action>();
            let orchestrator = match Orchestrator::new(tx).await {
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

            tui::run().await?;
        }
    }

    Ok(())
}
