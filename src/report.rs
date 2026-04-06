use std::collections::BTreeMap;

use colored::Colorize;

use crate::scanner::{looks_like_secret, Category, Report};

pub fn print_human(report: &Report, quiet: bool, verbose: bool) {
    if report.findings.is_empty() {
        if !quiet {
            println!("{}", "marmot: clean repo, nothing to worry about.".green());
        }
        return;
    }

    // Tracked-but-risky LOUD warnings
    let tracked: Vec<_> = report.findings.iter().filter(|f| f.tracked).collect();
    if !tracked.is_empty() {
        println!(
            "{}",
            "!! TRACKED RISKY FILES (these are leaks, fix now) !!"
                .red()
                .bold()
        );
        for f in &tracked {
            println!("  {} {} ({})", "✗".red().bold(), f.path.red(), f.pattern);
        }
        println!();
    }

    // Secrets section
    let secrets: Vec<_> = report
        .findings
        .iter()
        .filter(|f| looks_like_secret(file_name(&f.path)))
        .collect();
    if !secrets.is_empty() {
        println!("{}", "SECRETS".yellow().bold());
        for f in &secrets {
            let marker = if f.tracked { "TRACKED" } else { "untracked" };
            println!("  - {} [{}]", f.path.yellow(), marker);
        }
        println!();
    }

    // All findings grouped by category (only when verbose, otherwise summary)
    if verbose {
        let mut by_cat: BTreeMap<u8, Vec<&_>> = BTreeMap::new();
        for f in &report.findings {
            by_cat.entry(f.category as u8).or_default().push(f);
        }
        for (_, list) in by_cat {
            if let Some(first) = list.first() {
                println!("{}", first.category.label().bold());
                for f in list {
                    println!("  - {} ({} bytes)", f.path, f.size);
                }
                println!();
            }
        }
    }

    // Suggested .gitignore
    if !report.suggested.is_empty() {
        println!("{}", "Suggested .gitignore additions:".cyan().bold());
        let mut current: Option<Category> = None;
        for s in &report.suggested {
            if current != Some(s.category) {
                println!("  # {}", s.category.label());
                current = Some(s.category);
            }
            println!("  {}", s.pattern);
        }
        println!();
    }

    if !quiet {
        println!(
            "{} {} issues found.",
            "marmot:".bold(),
            report.findings.len()
        );
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
