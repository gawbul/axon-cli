use rig::completion::ToolDefinition;
use rig::tool::Tool;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;
use tokio::process::Command;

#[derive(Error, Debug, Serialize, Deserialize)]
pub enum ShellError {
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}

#[derive(Deserialize)]
pub struct ExecuteCommandArgs {
    /// The command to execute
    pub command: String,
}

#[derive(Serialize, Deserialize)]
pub struct ExecuteCommand {
    #[serde(skip)]
    pub workspace_dir: PathBuf,
}

impl Tool for ExecuteCommand {
    const NAME: &'static str = "execute_command";
    type Error = ShellError;
    type Args = ExecuteCommandArgs;
    type Output = String;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description:
                "Executes a shell command and returns its output (stdout and stderr combined)."
                    .to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "command": { "type": "string", "description": "The command to execute" }
                },
                "required": ["command"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        tracing::info!(command = %args.command, "Executing shell command");

        let output = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", &args.command])
                .current_dir(&self.workspace_dir)
                .output()
                .await
        } else {
            Command::new("sh")
                .args(["-c", &args.command])
                .current_dir(&self.workspace_dir)
                .output()
                .await
        }
        .map_err(|e| ShellError::ExecutionFailed(e.to_string()))?;

        let result = format!(
            "Exit Code: {}\nSTDOUT:\n{}\nSTDERR:\n{}",
            output.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        Ok(result)
    }
}
