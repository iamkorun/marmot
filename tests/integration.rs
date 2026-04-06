use std::fs;
use std::process::Command;

use assert_cmd::prelude::*;
use predicates::prelude::*;
use tempfile::TempDir;

fn marmot() -> Command {
    Command::cargo_bin("marmot").unwrap()
}

fn init_repo(dir: &std::path::Path) {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("init")
        .arg("-q")
        .status()
        .unwrap();
}

#[test]
fn clean_repo_exits_zero() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join("README.md"), "hello").unwrap();
    fs::write(tmp.path().join(".gitignore"), "target/\n").unwrap();
    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--no-color")
        .assert()
        .success()
        .stdout(predicate::str::contains("clean repo"));
}

#[test]
fn detects_env_file() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "SECRET=1").unwrap();
    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--no-color")
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains(".env"));
}

#[test]
fn detects_target_dir() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::create_dir_all(tmp.path().join("target")).unwrap();
    fs::write(tmp.path().join("target/foo"), "x").unwrap();
    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--no-color")
        .assert()
        .failure()
        .stdout(predicate::str::contains("target/"));
}

#[test]
fn detects_large_file() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    let big = vec![0u8; 2 * 1024 * 1024];
    fs::write(tmp.path().join("blob.bin"), big).unwrap();
    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .args(["--max-size", "1"])
        .arg("--no-color")
        .assert()
        .failure()
        .stdout(predicate::str::contains("blob.bin"));
}

#[test]
fn fix_appends_to_gitignore() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "SECRET=1").unwrap();
    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--fix")
        .arg("--no-color")
        .assert()
        .failure();
    let gi = fs::read_to_string(tmp.path().join(".gitignore")).unwrap();
    assert!(gi.contains("# added by marmot"));
    assert!(gi.contains(".env"));
}

#[test]
fn json_output_is_valid() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "x").unwrap();
    let out = marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--json")
        .arg("--no-color")
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(json["findings"].is_array());
    assert!(!json["findings"].as_array().unwrap().is_empty());
}

#[test]
fn secrets_section_shown() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join("server.pem"), "x").unwrap();
    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--no-color")
        .assert()
        .failure()
        .stdout(predicate::str::contains("SECRETS"));
}

#[test]
fn skips_already_gitignored_pattern_in_suggestions() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".gitignore"), ".env\n").unwrap();
    fs::write(tmp.path().join(".env"), "x").unwrap();
    let out = marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--json")
        .arg("--no-color")
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let suggested = json["suggested"].as_array().unwrap();
    assert!(
        suggested.iter().all(|s| s["pattern"] != ".env"),
        "should not re-suggest .env"
    );
}

#[test]
fn target_dir_produces_single_finding() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::create_dir_all(tmp.path().join("target")).unwrap();
    for i in 0..50 {
        fs::write(tmp.path().join(format!("target/file{i}.txt")), "x").unwrap();
    }
    let out = marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--json")
        .arg("--no-color")
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let findings = json["findings"].as_array().unwrap();
    assert_eq!(
        findings.len(),
        1,
        "expected exactly 1 finding for target/, got {}: {:?}",
        findings.len(),
        findings
    );
    assert_eq!(findings[0]["pattern"], "target/");
}

#[test]
fn honors_existing_gitignore_target() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".gitignore"), "target/\n").unwrap();
    fs::create_dir_all(tmp.path().join("target")).unwrap();
    fs::write(tmp.path().join("target/foo"), "x").unwrap();
    let out = marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--json")
        .arg("--no-color")
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let findings = json["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 0, "expected 0 findings, got {findings:?}");
}

#[test]
fn fix_is_idempotent() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "x").unwrap();
    for _ in 0..2 {
        let _ = marmot()
            .args(["--path"])
            .arg(tmp.path())
            .arg("--fix")
            .arg("--no-color")
            .assert();
    }
    let gi = fs::read_to_string(tmp.path().join(".gitignore")).unwrap();
    let header_count = gi.matches("# added by marmot").count();
    assert_eq!(
        header_count, 1,
        "expected 1 marmot header, got {header_count}\n{gi}"
    );
    let env_count = gi.lines().filter(|l| l.trim() == ".env").count();
    assert_eq!(env_count, 1, "expected 1 .env line, got {env_count}\n{gi}");
}

#[test]
fn version_flag() {
    marmot()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("marmot"));
}

/// Helper: stage a file with `git add` so it shows up as tracked.
fn git_add(dir: &std::path::Path, file: &str) {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["add", file])
        .status()
        .unwrap();
}

#[test]
fn tracked_secret_exits_two() {
    // Untracked .env exits 1 (suggestion). Tracked .env exits 2 (real leak).
    // This is the documented contract — CI gates rely on it.
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "SECRET=1").unwrap();
    git_add(tmp.path(), ".env");

    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--no-color")
        .assert()
        .code(2)
        .stdout(predicate::str::contains("TRACKED"));
}

#[test]
fn untracked_env_exits_one() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "SECRET=1").unwrap();

    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--no-color")
        .assert()
        .code(1);
}

#[test]
fn verbose_and_quiet_are_mutually_exclusive() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());

    marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--verbose")
        .arg("--quiet")
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot be used"));
}

#[test]
fn nonexistent_path_returns_error_exit_code() {
    marmot()
        .args(["--path", "/this/path/definitely/does/not/exist/marmot"])
        .arg("--no-color")
        .assert()
        .code(3)
        .stderr(predicate::str::contains("error"));
}

#[test]
fn json_output_includes_tracked_flag() {
    let tmp = TempDir::new().unwrap();
    init_repo(tmp.path());
    fs::write(tmp.path().join(".env"), "x").unwrap();
    git_add(tmp.path(), ".env");

    let out = marmot()
        .args(["--path"])
        .arg(tmp.path())
        .arg("--json")
        .arg("--no-color")
        .output()
        .unwrap();

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let findings = json["findings"].as_array().unwrap();
    let env_finding = findings
        .iter()
        .find(|f| f["path"] == ".env")
        .expect(".env should be in findings");
    assert_eq!(env_finding["tracked"], true);
}
