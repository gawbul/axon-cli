use crate::agent::context::ProjectContext;
use crate::agent::status::{StatusInfo, UsageHook};
use crate::agent::tui::app::Action;
use crate::tools::file::{ListDirectory, ReadFile, WriteFile};
use crate::tools::shell::ExecuteCommand;
use rig::agent::Agent;
use rig::client::{CompletionClient, Nothing};
use rig::completion::Chat;
use rig::completion::message::Message;
use rig::providers::ollama;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};
use tokio::sync::{Mutex, mpsc};

const DEFAULT_OLLAMA_ENDPOINT: &str = "http://localhost:11434";
const DEFAULT_OLLAMA_MODEL: &str = "llama3.1";

pub struct Orchestrator {
    agent: Agent<ollama::CompletionModel, UsageHook>,
    chat_history: Mutex<Vec<Message>>,
    pub status: Arc<StdMutex<StatusInfo>>,
}

/// Query Ollama's /api/show endpoint to get model context window size.
async fn query_context_window(endpoint: &str, model: &str) -> u64 {
    #[derive(serde::Deserialize)]
    struct ModelInfo {
        #[serde(default)]
        model_info: serde_json::Value,
    }

    let url = format!("{endpoint}/api/show");
    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .json(&serde_json::json!({"name": model}))
        .send()
        .await;

    match resp {
        Ok(r) if r.status().is_success() => {
            if let Ok(info) = r.json::<ModelInfo>().await {
                // Ollama returns context length in model_info under various keys
                for key in [
                    "llama.context_length",
                    "context_length",
                    "general.context_length",
                ] {
                    if let Some(v) = info.model_info.get(key).and_then(|v| v.as_u64()) {
                        return v;
                    }
                }
            }
            0
        }
        _ => 0,
    }
}

impl Orchestrator {
    pub async fn new(action_tx: mpsc::UnboundedSender<Action>) -> anyhow::Result<Self> {
        let settings = crate::config::Settings::load();

        let model_name = std::env::var("OLLAMA_MODEL")
            .ok()
            .or(settings.ollama_model)
            .unwrap_or_else(|| DEFAULT_OLLAMA_MODEL.to_string());

        let endpoint = std::env::var("OLLAMA_ENDPOINT")
            .ok()
            .or(settings.ollama_endpoint)
            .or_else(|| std::env::var("OLLAMA_API_BASE_URL").ok())
            .unwrap_or_else(|| DEFAULT_OLLAMA_ENDPOINT.to_string());

        let workspace_dir = settings
            .workspace_dir
            .as_deref()
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());

        let context_window = query_context_window(&endpoint, &model_name).await;

        let status = Arc::new(StdMutex::new(StatusInfo::new(
            model_name.clone(),
            context_window,
        )));

        let hook = UsageHook {
            status: status.clone(),
            action_tx: Arc::new(action_tx),
            approved_tools: Arc::new(StdMutex::new(HashSet::new())),
        };

        let client = ollama::Client::builder()
            .api_key(Nothing)
            .base_url(&endpoint)
            .build()?;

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
            .hook(hook)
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
            status,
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

    pub fn statusline_fields(&self) -> Vec<String> {
        let settings = crate::config::Settings::load();
        settings.statusline.unwrap_or_else(|| {
            vec![
                "model".to_string(),
                "context".to_string(),
                "tokens".to_string(),
                "tps".to_string(),
            ]
        })
    }
}

#[allow(dead_code)]
const _: () = {
    fn assert_send_sync<T: Send + Sync>() {}
    fn _check() {
        assert_send_sync::<Orchestrator>();
    }
};
