use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use tempfile::tempdir;

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_ac-select")
}

#[test]
fn cli_help_exits_successfully() {
    let output = Command::new(bin_path()).arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ac-select"));
    assert!(stdout.contains("scan"));
    assert!(stdout.contains("update"));
    assert!(stdout.contains("cache-path"));
}

#[test]
fn cli_cache_path_prints_ac_select_llms_txt() {
    let cache_dir = tempdir().unwrap();
    let output = Command::new(bin_path())
        .arg("cache-path")
        .env("XDG_CACHE_HOME", cache_dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let expected_suffix = Path::new("ac-select").join("llms.txt");
    assert!(Path::new(stdout.trim()).ends_with(&expected_suffix));
}

#[test]
fn cli_scan_offline_json_end_to_end() {
    let project_dir = tempdir().unwrap();
    fs::write(
        project_dir.path().join("Cargo.toml"),
        "[package]\nname = \"demo\"\n",
    )
    .unwrap();
    fs::write(project_dir.path().join("Dockerfile"), "FROM rust:1.82\n").unwrap();

    let cache_home = tempdir().unwrap();
    let ac_cache = cache_home.path().join("ac-select");
    fs::create_dir_all(&ac_cache).unwrap();
    fs::write(
        ac_cache.join("llms.txt"),
        include_str!("fixtures/sample_llms.txt"),
    )
    .unwrap();

    let output = Command::new(bin_path())
        .args(["scan", project_dir.path().to_str().unwrap()])
        .args(["--offline", "--json", "--limit", "3"])
        .env("XDG_CACHE_HOME", cache_home.path())
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    let parsed: Value = serde_json::from_str(&stdout).unwrap();
    assert!(parsed["detected_tech"]["rust"].as_u64().unwrap() >= 1);
    assert!(parsed["detected_tech"]["docker"].as_u64().unwrap() >= 1);
    let recs = parsed["recommendations"].as_array().unwrap();
    assert_ne!(recs.len(), 0);
    assert!(recs.len() <= 3);
}

#[test]
fn cli_scan_rejects_conflicting_refresh_and_offline_flags() {
    let project_dir = tempdir().unwrap();
    let output = Command::new(bin_path())
        .args(["scan", project_dir.path().to_str().unwrap()])
        .args(["--refresh", "--offline"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Cannot use --refresh and --offline together"));
}
