use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::Serialize;
use walkdir::WalkDir;

/// Category of a risky file/pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Secrets,
    Build,
    Os,
    Editor,
    Logs,
    LargeFiles,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Secrets => "Secrets",
            Category::Build => "Build",
            Category::Os => "OS",
            Category::Editor => "Editor",
            Category::Logs => "Logs",
            Category::LargeFiles => "Large files",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub path: String,
    pub category: Category,
    pub pattern: String,
    pub tracked: bool,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub suggested: Vec<Suggestion>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    pub category: Category,
    pub pattern: String,
}

/// Match a single file name (not full path) against a risky pattern.
/// Returns `(category, suggested_gitignore_pattern)` if matched.
pub fn classify(name: &str, is_dir: bool) -> Option<(Category, &'static str)> {
    // Directory matches
    if is_dir {
        return match name {
            "node_modules" => Some((Category::Build, "node_modules/")),
            "target" => Some((Category::Build, "target/")),
            "dist" => Some((Category::Build, "dist/")),
            "build" => Some((Category::Build, "build/")),
            "__pycache__" => Some((Category::Build, "__pycache__/")),
            ".venv" => Some((Category::Build, ".venv/")),
            "venv" => Some((Category::Build, "venv/")),
            _ => None,
        };
    }

    // Exact-name files
    match name {
        ".env" => return Some((Category::Secrets, ".env")),
        "id_rsa" => return Some((Category::Secrets, "id_rsa")),
        "id_dsa" => return Some((Category::Secrets, "id_dsa")),
        ".DS_Store" => return Some((Category::Os, ".DS_Store")),
        "Thumbs.db" => return Some((Category::Os, "Thumbs.db")),
        _ => {}
    }

    // .env.* (e.g. .env.local)
    if name.starts_with(".env.") {
        return Some((Category::Secrets, ".env.*"));
    }

    // credentials*
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("credentials") {
        return Some((Category::Secrets, "credentials*"));
    }

    // Extension-based
    if let Some(ext) = Path::new(name).extension().and_then(|e| e.to_str()) {
        match ext {
            "key" => return Some((Category::Secrets, "*.key")),
            "pem" => return Some((Category::Secrets, "*.pem")),
            "pfx" => return Some((Category::Secrets, "*.pfx")),
            "log" => return Some((Category::Logs, "*.log")),
            "pyc" => return Some((Category::Build, "*.pyc")),
            "swp" => return Some((Category::Editor, "*.swp")),
            "bak" => return Some((Category::Editor, "*.bak")),
            _ => {}
        }
    }

    None
}

/// Returns true if the name "looks like a secret" (for the SECRETS section).
pub fn looks_like_secret(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower == ".env" || lower.starts_with(".env.") {
        return true;
    }
    if lower.starts_with("credentials") {
        return true;
    }
    if let Some(ext) = Path::new(name).extension().and_then(|e| e.to_str()) {
        matches!(ext, "key" | "pem" | "pfx")
    } else {
        false
    }
}

/// Read existing .gitignore patterns (raw lines, trimmed, no comments/blanks).
pub fn read_gitignore(root: &Path) -> HashSet<String> {
    let mut set = HashSet::new();
    let path = root.join(".gitignore");
    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            set.insert(trimmed.to_string());
        }
    }
    set
}

/// Check whether a path (relative to repo root) is covered by an existing
/// .gitignore pattern set. Supports the common forms marmot itself emits:
/// `name`, `name/`, `*.ext`, `name.*`, `prefix*`, and full relative paths.
pub fn is_path_ignored(rel: &str, is_dir: bool, patterns: &HashSet<String>) -> bool {
    if patterns.is_empty() {
        return false;
    }
    let basename = Path::new(rel)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let segments: Vec<&str> = rel.split('/').collect();

    for pat in patterns {
        // strip leading slash (anchored-to-root in gitignore syntax)
        let p = pat.strip_prefix('/').unwrap_or(pat.as_str());
        if p == rel || p == basename {
            return true;
        }
        // anchored bare name like "/target" should also match the dir
        if !p.contains('/') && segments.first().is_some_and(|s| *s == p) {
            return true;
        }
        if let Some(dir_name) = p.strip_suffix('/') {
            if (is_dir && basename == dir_name) || segments.contains(&dir_name) {
                return true;
            }
        }
        if let Some(ext) = p.strip_prefix("*.") {
            if let Some(file_ext) = Path::new(&basename).extension().and_then(|e| e.to_str()) {
                if file_ext == ext {
                    return true;
                }
            }
        }
        if let Some(stem) = p.strip_suffix(".*") {
            if basename.starts_with(stem) && basename.len() > stem.len() {
                return true;
            }
        }
        if let Some(stem) = p.strip_suffix('*') {
            if !stem.is_empty() && basename.starts_with(stem) {
                return true;
            }
        }
    }
    false
}

/// Get tracked files via `git ls-files`. Returns set of paths relative to root.
pub fn tracked_files(root: &Path) -> HashSet<String> {
    let mut set = HashSet::new();
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files"])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                set.insert(line.to_string());
            }
        }
    }
    set
}

pub struct ScanOptions {
    pub max_size_bytes: u64,
}

pub fn scan(root: &Path, opts: &ScanOptions) -> Result<Report> {
    let root = root
        .canonicalize()
        .with_context(|| format!("cannot access path: {}", root.display()))?;
    let tracked = tracked_files(&root);
    let existing = read_gitignore(&root);

    let mut findings: Vec<Finding> = Vec::new();
    let mut suggested_set: HashSet<(Category, String)> = HashSet::new();

    let mut it = WalkDir::new(&root).follow_links(false).into_iter();
    while let Some(entry) = it.next() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if path == root {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().is_dir();

        // skip .git directory entirely
        if is_dir && name == ".git" {
            it.skip_current_dir();
            continue;
        }

        let rel = path.strip_prefix(&root).unwrap_or(path);
        let rel_str = rel.to_string_lossy().to_string();

        // honor existing .gitignore — skip anything already ignored
        if is_path_ignored(&rel_str, is_dir, &existing) {
            if is_dir {
                it.skip_current_dir();
            }
            continue;
        }

        // pattern classification
        if let Some((category, pat)) = classify(&name, is_dir) {
            if !existing.contains(pat) {
                suggested_set.insert((category, pat.to_string()));
            }
            let size = if is_dir {
                0
            } else {
                entry.metadata().map(|m| m.len()).unwrap_or(0)
            };
            findings.push(Finding {
                path: rel_str.clone(),
                category,
                pattern: pat.to_string(),
                tracked: tracked.contains(&rel_str),
                size,
            });
            if is_dir {
                // record one finding for the directory and don't descend
                it.skip_current_dir();
            }
            continue;
        }

        // large file detection
        if !is_dir {
            if let Ok(meta) = entry.metadata() {
                if meta.len() > opts.max_size_bytes {
                    let pat = rel_str.clone();
                    if !existing.contains(&pat) {
                        suggested_set.insert((Category::LargeFiles, pat.clone()));
                    }
                    findings.push(Finding {
                        path: rel_str.clone(),
                        category: Category::LargeFiles,
                        pattern: pat,
                        tracked: tracked.contains(&rel_str),
                        size: meta.len(),
                    });
                }
            }
        }
    }

    let mut suggested: Vec<Suggestion> = suggested_set
        .into_iter()
        .map(|(category, pattern)| Suggestion { category, pattern })
        .collect();
    suggested.sort_by(|a, b| (a.category as u8, &a.pattern).cmp(&(b.category as u8, &b.pattern)));

    Ok(Report {
        findings,
        suggested,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_env_file() {
        assert_eq!(classify(".env", false), Some((Category::Secrets, ".env")));
    }

    #[test]
    fn classify_env_variant() {
        assert_eq!(
            classify(".env.local", false),
            Some((Category::Secrets, ".env.*"))
        );
    }

    #[test]
    fn classify_pem_key() {
        assert_eq!(
            classify("server.pem", false),
            Some((Category::Secrets, "*.pem"))
        );
    }

    #[test]
    fn classify_node_modules_dir() {
        assert_eq!(
            classify("node_modules", true),
            Some((Category::Build, "node_modules/"))
        );
    }

    #[test]
    fn classify_target_dir_only_when_dir() {
        assert_eq!(classify("target", true), Some((Category::Build, "target/")));
        assert_eq!(classify("target", false), None);
    }

    #[test]
    fn classify_log_file() {
        assert_eq!(
            classify("server.log", false),
            Some((Category::Logs, "*.log"))
        );
    }

    #[test]
    fn classify_ds_store() {
        assert_eq!(
            classify(".DS_Store", false),
            Some((Category::Os, ".DS_Store"))
        );
    }

    #[test]
    fn classify_unknown() {
        assert_eq!(classify("README.md", false), None);
    }

    #[test]
    fn secret_detection() {
        assert!(looks_like_secret(".env"));
        assert!(looks_like_secret(".env.production"));
        assert!(looks_like_secret("credentials.json"));
        assert!(looks_like_secret("server.key"));
        assert!(!looks_like_secret("README.md"));
    }
}
