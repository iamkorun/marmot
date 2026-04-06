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
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("cannot open {}", path.display()))?;

    writeln!(file, "\n# added by marmot")?;
    let mut current: Option<crate::scanner::Category> = None;
    for s in &report.suggested {
        if current != Some(s.category) {
            writeln!(file, "# {}", s.category.label())?;
            current = Some(s.category);
        }
        writeln!(file, "{}", s.pattern)?;
    }
    Ok(report.suggested.len())
}
