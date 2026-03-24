use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ctx")]
#[command(about = "Ctx: An autonomous agentic workflow tool for systems engineering", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new ctx project or environment
    Init,
    /// Run an autonomous task once
    Run {
        /// The task or prompt to execute
        #[arg(short, long)]
        task: String,
    },
    /// Enter an interactive chat session (REPL)
    Chat,
}
