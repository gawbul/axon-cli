use ignore::WalkBuilder;
use serde::Serialize;
use std::path::Path;

const MAX_FILES: usize = 200;

#[derive(Serialize, Debug)]
pub struct ProjectContext {
    pub current_dir: String,
    pub files: Vec<String>,
    pub truncated_count: usize,
    pub os: String,
    pub arch: String,
}

impl ProjectContext {
    pub fn gather() -> anyhow::Result<Self> {
        let current_dir = std::env::current_dir()?;
        let (files, truncated_count) = list_files(&current_dir);

        Ok(Self {
            current_dir: current_dir.to_string_lossy().to_string(),
            files,
            truncated_count,
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
        })
    }
}

fn list_files(path: &Path) -> (Vec<String>, usize) {
    let mut files = Vec::new();
    let walker = WalkBuilder::new(path)
        .hidden(false)
        .git_ignore(true)
        .build();

    for entry in walker.flatten() {
        if entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
            let relative_path = entry.path().strip_prefix(path).unwrap_or(entry.path());
            files.push(relative_path.to_string_lossy().to_string());
        }
    }

    let total = files.len();
    let truncated_count = total.saturating_sub(MAX_FILES);
    files.truncate(MAX_FILES);
    (files, truncated_count)
}
