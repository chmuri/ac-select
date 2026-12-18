use std::fs;

use ac_select::scanner::scan_project;
use tempfile::tempdir;

#[test]
fn detects_rust_docker_terraform_and_ts_markers() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::write(root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
    fs::write(root.join("Dockerfile"), "FROM rust:1.82\n").unwrap();
    fs::write(root.join("main.tf"), "terraform {}\n").unwrap();
    fs::write(root.join("package.json"), "{}\n").unwrap();
    fs::write(root.join("tsconfig.json"), "{}\n").unwrap();

    let tags = scan_project(root).unwrap();

    assert!(tags.contains_key("rust"));
    assert!(tags.contains_key("docker"));
    assert!(tags.contains_key("terraform"));
    assert!(tags.contains_key("javascript"));
    assert!(tags.contains_key("node"));
    assert!(tags.contains_key("typescript"));
}

#[test]
fn detects_all_supported_ecosystem_markers() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::write(root.join("app.csproj"), "<Project />\n").unwrap();
    fs::write(root.join("go.mod"), "module example.com/app\n").unwrap();
    fs::write(root.join("pyproject.toml"), "[project]\nname = \"app\"\n").unwrap();
    fs::write(root.join("ansible.cfg"), "[defaults]\n").unwrap();
    fs::write(root.join("nginx.conf"), "events {}\n").unwrap();
    fs::write(root.join(".gitlab-ci.yml"), "stages: [test]\n").unwrap();
    fs::write(root.join("Chart.yaml"), "apiVersion: v2\nname: demo\n").unwrap();
    fs::create_dir_all(root.join(".github").join("workflows")).unwrap();
    fs::write(
        root.join(".github").join("workflows").join("ci.yml"),
        "name: CI\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("k8s")).unwrap();

    let tags = scan_project(root).unwrap();

    for expected in [
        "dotnet",
        "csharp",
        "go",
        "python",
        "ansible",
        "nginx",
        "gitlab-ci",
        "github-actions",
        "kubernetes",
        "helm",
    ] {
        assert!(tags.contains_key(expected), "missing tag: {expected}");
    }
}

#[test]
fn ignores_target_node_modules_and_git_directories() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::create_dir_all(root.join("target").join("debug")).unwrap();
    fs::write(root.join("target").join("debug").join("Cargo.toml"), "").unwrap();

    fs::create_dir_all(root.join("node_modules").join("pkg")).unwrap();
    fs::write(
        root.join("node_modules").join("pkg").join("package.json"),
        "{}",
    )
    .unwrap();
    fs::write(
        root.join("node_modules").join("pkg").join("tsconfig.json"),
        "{}",
    )
    .unwrap();

    fs::create_dir_all(root.join(".git").join("hooks")).unwrap();
    fs::write(root.join(".git").join("hooks").join("Dockerfile"), "").unwrap();

    let tags = scan_project(root).unwrap();
    assert!(
        tags.is_empty(),
        "expected no tags from ignored dirs, got: {tags:?}"
    );
}
