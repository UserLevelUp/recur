//! Cross-binary behavior retained by the 0.2.9 safety review.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn query(dir: &Path, args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn redirected_tree_and_files_retain_automatic_json() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("main.alpha.md"), "fixture").unwrap();
    for mut args in [
        vec!["tree"],
        vec!["tree", "main"],
        vec!["tree", "main", "--show-sep"],
        vec!["files", "main.**"],
    ] {
        let redirected = query(dir.path(), &args);
        assert!(redirected.to_string().contains("main"), "{args:?}");
        args.push("--json");
        assert_eq!(redirected, query(dir.path(), &args));
    }
}

#[test]
fn watch_query_keeps_paths_relative_and_does_not_create_state() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(".recur")).unwrap();
    let args = ["watch", "--json"];
    assert_eq!(query(root, &args), serde_json::json!([]));
    assert!(!root.join(".recur/watch").exists());

    let path = Path::new(".recur/watch/recur-watch.one.status.current.md");
    fs::create_dir(root.join(".recur/watch")).unwrap();
    fs::write(root.join(path), "state = active\nack = accepted\n").unwrap();
    let result = query(root, &args);
    assert_eq!(Path::new(result[0]["path"].as_str().unwrap()), path);
}

#[cfg(unix)]
#[test]
fn broken_local_watch_directory_never_selects_parent() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(".recur")).unwrap();
    fs::write(root.join(".recur/config.toml"), "").unwrap();
    let child = root.join("child");
    fs::create_dir(&child).unwrap();
    assert_eq!(
        recur::watch_eventness::status_root(&child).unwrap(),
        root.canonicalize().unwrap()
    );
    std::os::unix::fs::symlink(child.join("missing"), child.join(".recur")).unwrap();
    assert!(recur::watch_eventness::status_root(&child).is_err());
    assert!(recur::watch_eventness::configured_separator(&child).is_err());
    assert!(!root.join(".recur/watch").exists());
}
