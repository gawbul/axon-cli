use std::path::{Path, PathBuf};

pub fn validate_path(workspace: &Path, requested: &str) -> Result<PathBuf, String> {
    let workspace = workspace
        .canonicalize()
        .map_err(|e| format!("Failed to canonicalize workspace: {e}"))?;

    let requested_path = Path::new(requested);
    let resolved = if requested_path.is_absolute() {
        requested_path.to_path_buf()
    } else {
        workspace.join(requested_path)
    };

    let resolved = resolved
        .canonicalize()
        .map_err(|e| format!("Failed to resolve path '{}': {e}", requested))?;

    if !resolved.starts_with(&workspace) {
        return Err(format!(
            "Path '{}' escapes workspace '{}'",
            resolved.display(),
            workspace.display()
        ));
    }

    Ok(resolved)
}

/// Validate a path that may not exist yet (for write operations).
/// Checks that the parent directory is within the workspace.
pub fn validate_path_for_write(workspace: &Path, requested: &str) -> Result<PathBuf, String> {
    let workspace = workspace
        .canonicalize()
        .map_err(|e| format!("Failed to canonicalize workspace: {e}"))?;

    let requested_path = Path::new(requested);
    let resolved = if requested_path.is_absolute() {
        requested_path.to_path_buf()
    } else {
        workspace.join(requested_path)
    };

    // For new files, canonicalize the parent directory
    let parent = resolved
        .parent()
        .ok_or_else(|| "Path has no parent directory".to_string())?;

    let canonical_parent = parent
        .canonicalize()
        .map_err(|e| format!("Failed to resolve parent '{}': {e}", parent.display()))?;

    if !canonical_parent.starts_with(&workspace) {
        return Err(format!(
            "Path '{}' escapes workspace '{}'",
            resolved.display(),
            workspace.display()
        ));
    }

    // Return with canonical parent + original filename
    let filename = resolved
        .file_name()
        .ok_or_else(|| "Path has no filename".to_string())?;

    Ok(canonical_parent.join(filename))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_relative_path_within_workspace() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();
        fs::write(workspace.join("test.txt"), "hello").unwrap();

        let result = validate_path(workspace, "test.txt");
        assert!(result.is_ok());
        assert!(
            result
                .unwrap()
                .starts_with(workspace.canonicalize().unwrap())
        );
    }

    #[test]
    fn test_path_traversal_rejected() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();

        let result = validate_path(workspace, "../../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_absolute_path_outside_workspace_rejected() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();

        let result = validate_path(workspace, "/etc/hosts");
        assert!(result.is_err());
    }

    #[test]
    fn test_absolute_path_within_workspace() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();
        fs::write(workspace.join("ok.txt"), "ok").unwrap();

        let abs_path = workspace.canonicalize().unwrap().join("ok.txt");
        let result = validate_path(workspace, abs_path.to_str().unwrap());
        assert!(result.is_ok());
    }

    #[test]
    fn test_write_path_new_file() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();

        let result = validate_path_for_write(workspace, "newfile.txt");
        assert!(result.is_ok());
    }

    #[test]
    fn test_write_path_traversal_rejected() {
        let dir = tempdir().unwrap();
        let workspace = dir.path();

        let result = validate_path_for_write(workspace, "../../etc/evil.txt");
        assert!(result.is_err());
    }
}
