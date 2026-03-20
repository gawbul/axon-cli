use crate::agent::context::ProjectContext;
use crate::agent::tui::app::Action;
use crate::tools::file::{ListDirectory, ReadFile, WriteFile};
use crate::tools::shell::ExecuteCommand;
use rig::agent::Agent;
use rig::client::CompletionClient;
use rig::completion::Chat;
use rig::completion::message::Message;
use rig::providers::anthropic;
use std::path::PathBuf;
use tokio::sync::{Mutex, mpsc};

pub struct Orchestrator {
    agent: Agent<anthropic::completion::CompletionModel>,
    chat_history: Mutex<Vec<Message>>,
}

impl Orchestrator {
    pub fn new() -> anyhow::Result<Self> {
        let settings = crate::config::Settings::load();

        let model_name = settings
            .model
            .as_deref()
            .unwrap_or("claude-sonnet-4-6")
            .to_string();
        let workspace_dir = settings
            .workspace_dir
            .as_deref()
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());

        let api_key = std::env::var("ANTHROPIC_API_KEY")
            .ok()
            .or(settings.anthropic_api_key)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "ANTHROPIC_API_KEY is not set. Please set it via:\n\
                - Environment variable: ANTHROPIC_API_KEY\n\
                - Local settings: .axon/settings.json\n\
                - Global settings: ~/.axon/settings.json"
                )
            })?;

        let client = anthropic::Client::new(&api_key)?;

        let context = ProjectContext::gather()?;
        let files_list = context.files.join("\n");
        let truncation_note = if context.truncated_count > 0 {
            format!("\n... and {} more files", context.truncated_count)
        } else {
            String::new()
        };
        let preamble = format!(
            "You are Axon, an autonomous agentic workflow tool for systems engineering and development.\n\
            Current Context:\n\
            - OS: {}\n\
            - Architecture: {}\n\
            - Working Directory: {}\n\
            - Files in project:\n{}{}\n\n\
            You have access to tools to read/write files and execute shell commands.\n\
            When asked to perform a task, think step-by-step, use tools as needed, and provide a final summary.\n\
            Always explain your plan before executing tools.",
            context.os, context.arch, context.current_dir, files_list, truncation_note
        );

        let agent = client
            .agent(&model_name)
            .preamble(&preamble)
            .tool(ReadFile {
                workspace_dir: workspace_dir.clone(),
            })
            .tool(WriteFile {
                workspace_dir: workspace_dir.clone(),
            })
            .tool(ListDirectory {
                workspace_dir: workspace_dir.clone(),
            })
            .tool(ExecuteCommand { workspace_dir })
            .build();

        Ok(Self {
            agent,
            chat_history: Mutex::new(Vec::new()),
        })
    }

    pub async fn run_task(
        &self,
        task: &str,
        tx: Option<mpsc::UnboundedSender<Action>>,
    ) -> anyhow::Result<String> {
        if let Some(ref tx) = tx {
            tx.send(Action::SetStatus("Axon is thinking...".to_string()))
                .ok();
        }

        let history_snapshot = {
            let mut history = self.chat_history.lock().await;
            history.push(Message::user(task));
            history.clone()
        };

        let response = self.agent.chat(task, history_snapshot).await?;

        {
            let mut history = self.chat_history.lock().await;
            history.push(Message::assistant(&response));
        }

        if let Some(ref tx) = tx {
            tx.send(Action::AgentResponse(response.clone())).ok();
            tx.send(Action::SetStatus("Ready".to_string())).ok();
        }

        Ok(response)
    }
}

#[allow(dead_code)]
const _: () = {
    fn assert_send_sync<T: Send + Sync>() {}
    fn _check() {
        assert_send_sync::<Orchestrator>();
    }
};
