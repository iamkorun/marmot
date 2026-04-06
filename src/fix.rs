use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};

use crate::scanner::Report;

pub fn append_suggestions(root: &Path, report: &Report) -> Result<usize> {
    if report.suggested.is_empty() {
        return Ok(0);
    }
    let path = root.join(".gitignore");

    // read existing patterns to avoid duplicates
    let existing: HashSet<String> = std::fs::read_to_string(&path)
        .ok()
        .map(|content| {
            content
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect()
        })
        .unwrap_or_default();

    let already_has_marmot_block = std::fs::read_to_string(&path)
        .map(|c| c.contains("# added by marmot"))
        .unwrap_or(false);

    // filter out patterns already present
    let to_add: Vec<&crate::scanner::Suggestion> = report
        .suggested
        .iter()
        .filter(|s| !existing.contains(&s.pattern))
        .collect();

    if to_add.is_empty() {
        return Ok(0);
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("cannot open {}", path.display()))?;

    if !already_has_marmot_block {
        writeln!(file, "\n# added by marmot")?;
    }
    let mut current: Option<crate::scanner::Category> = None;
    for s in &to_add {
        if current != Some(s.category) {
            writeln!(file, "# {}", s.category.label())?;
            current = Some(s.category);
        }
        writeln!(file, "{}", s.pattern)?;
    }
    Ok(to_add.len())
}
