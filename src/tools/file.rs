use crate::tools::sandbox;
use rig::completion::ToolDefinition;
use rig::tool::Tool;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
pub enum FileError {
    #[error("File not found: {0}")]
    NotFound(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("IO error: {0}")]
    Io(String),
}

// Read File Tool
#[derive(Deserialize)]
pub struct ReadFileArgs {
    /// The path of the file to read
    pub path: String,
}

#[derive(Serialize, Deserialize)]
pub struct ReadFile {
    #[serde(skip)]
    pub workspace_dir: PathBuf,
}

impl Tool for ReadFile {
    const NAME: &'static str = "read_file";
    type Error = FileError;
    type Args = ReadFileArgs;
    type Output = String;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Reads the content of a file at the specified path.".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "The path of the file to read" }
                },
                "required": ["path"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let path =
            sandbox::validate_path(&self.workspace_dir, &args.path).map_err(FileError::Io)?;
        tokio::fs::read_to_string(&path)
            .await
            .map_err(|e| FileError::Io(e.to_string()))
    }
}

// Write File Tool
#[derive(Deserialize)]
pub struct WriteFileArgs {
    /// The path of the file to write to
    pub path: String,
    /// The content to write into the file
    pub content: String,
}

#[derive(Serialize, Deserialize)]
pub struct WriteFile {
    #[serde(skip)]
    pub workspace_dir: PathBuf,
}

impl Tool for WriteFile {
    const NAME: &'static str = "write_file";
    type Error = FileError;
    type Args = WriteFileArgs;
    type Output = String;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description:
                "Writes content to a file at the specified path, overwriting if it exists."
                    .to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "The path of the file to write" },
                    "content": { "type": "string", "description": "The content to write" }
                },
                "required": ["path", "content"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let path = sandbox::validate_path_for_write(&self.workspace_dir, &args.path)
            .map_err(FileError::Io)?;
        tokio::fs::write(&path, &args.content)
            .await
            .map(|_| format!("Successfully wrote to {}", args.path))
            .map_err(|e| FileError::Io(e.to_string()))
    }
}

// List Directory Tool
#[derive(Deserialize)]
pub struct ListDirectoryArgs {
    /// The directory path to list
    pub path: String,
}

#[derive(Serialize, Deserialize)]
pub struct ListDirectory {
    #[serde(skip)]
    pub workspace_dir: PathBuf,
}

impl Tool for ListDirectory {
    const NAME: &'static str = "list_directory";
    type Error = FileError;
    type Args = ListDirectoryArgs;
    type Output = Vec<String>;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Lists the files and directories in a given path.".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "The directory path to list" }
                },
                "required": ["path"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let path =
            sandbox::validate_path(&self.workspace_dir, &args.path).map_err(FileError::Io)?;
        let mut entries = tokio::fs::read_dir(&path)
            .await
            .map_err(|e| FileError::Io(e.to_string()))?;

        let mut result = Vec::new();
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| FileError::Io(e.to_string()))?
        {
            result.push(entry.file_name().to_string_lossy().to_string());
        }
        Ok(result)
    }
}
