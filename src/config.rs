use directories::UserDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Settings {
    #[serde(rename = "OLLAMA_ENDPOINT")]
    pub ollama_endpoint: Option<String>,
    #[serde(rename = "OLLAMA_MODEL")]
    pub ollama_model: Option<String>,
    #[serde(rename = "WORKSPACE_DIR")]
    pub workspace_dir: Option<String>,
    #[serde(rename = "STATUSLINE")]
    pub statusline: Option<Vec<String>>,
}

impl Settings {
    /// Load settings from local and global config files.
    /// Local config takes precedence over global.
    pub fn load() -> Self {
        let global_settings = Self::load_from_path(Self::global_config_path());
        let local_settings = Self::load_from_path(Self::local_config_path());

        // Merge settings: local takes precedence
        Self {
            ollama_endpoint: local_settings
                .ollama_endpoint
                .or(global_settings.ollama_endpoint),
            ollama_model: local_settings.ollama_model.or(global_settings.ollama_model),
            workspace_dir: local_settings
                .workspace_dir
                .or(global_settings.workspace_dir),
            statusline: local_settings.statusline.or(global_settings.statusline),
        }
    }

    fn load_from_path(path: Option<PathBuf>) -> Self {
        match path {
            Some(p) if p.exists() => match fs::read_to_string(p) {
                Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
                Err(_) => Self::default(),
            },
            _ => Self::default(),
        }
    }

    fn global_config_path() -> Option<PathBuf> {
        UserDirs::new().map(|dirs| dirs.home_dir().join(".axon").join("settings.json"))
    }

    fn local_config_path() -> Option<PathBuf> {
        Some(PathBuf::from(".axon").join("settings.json"))
    }
}
