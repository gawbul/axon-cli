use crate::agent::tui::app::{Action, ApprovalResponse};
use rig::agent::{HookAction, PromptHook, ToolCallHookAction};
use rig::completion::{CompletionModel, CompletionResponse};
use rig::message::Message;
use rig::providers::ollama;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, Clone)]
pub struct StatusInfo {
    pub model: String,
    pub context_window: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
    pub tokens_per_second: f64,
}

impl StatusInfo {
    pub fn new(model: String, context_window: u64) -> Self {
        Self {
            model,
            context_window,
            input_tokens: 0,
            output_tokens: 0,
            total_tokens: 0,
            tokens_per_second: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UsageHook {
    pub status: Arc<Mutex<StatusInfo>>,
    pub action_tx: Arc<mpsc::UnboundedSender<Action>>,
    pub approved_tools: Arc<Mutex<HashSet<String>>>,
}

impl PromptHook<ollama::CompletionModel> for UsageHook {
    async fn on_completion_response(
        &self,
        _prompt: &Message,
        response: &CompletionResponse<<ollama::CompletionModel as CompletionModel>::Response>,
    ) -> HookAction {
        let mut status = self.status.lock().unwrap();
        status.input_tokens = response.usage.input_tokens;
        status.output_tokens = response.usage.output_tokens;
        status.total_tokens = response.usage.total_tokens;

        // Calculate tokens/sec from Ollama's eval timing
        // eval_duration is in nanoseconds
        if let (Some(eval_count), Some(eval_duration)) = (
            response.raw_response.eval_count,
            response.raw_response.eval_duration,
        ) && eval_duration > 0
        {
            status.tokens_per_second = eval_count as f64 / (eval_duration as f64 / 1_000_000_000.0);
        }

        HookAction::cont()
    }

    async fn on_tool_call(
        &self,
        tool_name: &str,
        _tool_call_id: Option<String>,
        _internal_call_id: &str,
        args: &str,
    ) -> ToolCallHookAction {
        // Check if this tool is already session-approved
        {
            let approved = self.approved_tools.lock().unwrap();
            if approved.contains(tool_name) {
                return ToolCallHookAction::cont();
            }
        }

        // Send approval request to TUI and wait for response
        let (response_tx, response_rx) = oneshot::channel();
        let send_result = self.action_tx.send(Action::ToolApproval {
            tool_name: tool_name.to_string(),
            args: args.to_string(),
            response_tx,
        });

        if send_result.is_err() {
            return ToolCallHookAction::skip("Tool approval channel closed");
        }

        match response_rx.await {
            Ok(ApprovalResponse::Yes) => ToolCallHookAction::cont(),
            Ok(ApprovalResponse::Always) => {
                let mut approved = self.approved_tools.lock().unwrap();
                approved.insert(tool_name.to_string());
                ToolCallHookAction::cont()
            }
            Ok(ApprovalResponse::No) => ToolCallHookAction::skip("User denied tool execution"),
            Err(_) => ToolCallHookAction::skip("Tool approval channel closed"),
        }
    }
}
