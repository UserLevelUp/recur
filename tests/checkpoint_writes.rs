//! Boundary tests for project-configured and user-selected checkpoint logs.
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

fn configure(root: &Path, file: &Path) {
    fs::create_dir_all(root.join(".recur")).unwrap();
    let path = serde_json::to_string(file).unwrap();
    fs::write(
        root.join(".recur/config.toml"),
        format!("[checkpoint]\nfile = {path}\n"),
    )
    .unwrap();
}

fn checkpoint(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_recur-git"));
    command.current_dir(root).arg("checkpoint");
    command
}

fn append(root: &Path) -> Command {
    let mut command = checkpoint(root);
    command.arg("--append-parallel");
    command
}

#[test]
fn configured_log_stays_in_project_but_file_override_is_explicit() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("project");
    let child = root.join("child");
    fs::create_dir_all(&child).unwrap();
    let outside = temp.path().join("outside/log.md");
    for file in [
        Path::new("../outside/log.md"),
        &outside,
        Path::new("unused/../../outside/log.md"),
    ] {
        configure(&root, file);
        assert!(checkpoint(&child)
            .arg("--snapshot")
            .output()
            .unwrap()
            .status
            .success());
        assert!(!append(&child).output().unwrap().status.success());
        assert!(!root.join("unused").exists());
        assert!(!temp.path().join("outside").exists());
    }
    let out = append(&child)
        .args(["--file", "../../outside/log.md"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(outside.is_file());
    let inside = root.join("notes/log.md");
    configure(&root, &inside);
    let out = append(&child).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(inside.is_file());
}

#[test]
fn concurrent_entries_preserve_old_bytes_and_leave_hard_link_alone() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let original = root.join("original");
    let log = root.join("log.md");
    let prior = b"\xffexisting record\n";
    configure(root, Path::new("log.md"));
    fs::write(&original, prior).unwrap();
    fs::hard_link(&original, &log).unwrap();
    let writers: Vec<_> = (0..5)
        .map(|i| {
            append(root)
                .args(["--checkpoint-id", &format!("writer-{i}")])
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for writer in writers {
        let out = writer.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert_eq!(fs::read(original).unwrap(), prior);
    let bytes = fs::read(log).unwrap();
    let records = std::str::from_utf8(bytes.strip_prefix(prior.as_slice()).unwrap()).unwrap();
    for i in 0..5 {
        assert_eq!(records.matches(&format!("### writer-{i}\n")).count(), 1);
    }
}

#[test]
fn read_only_logs_and_directories_are_not_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    configure(root, Path::new("log"));
    let log = root.join("log");
    fs::create_dir(&log).unwrap();
    assert!(!append(root).output().unwrap().status.success());
    fs::remove_dir(&log).unwrap();
    fs::write(&log, "retain").unwrap();
    let original = log.metadata().unwrap().permissions();
    let mut perms = original.clone();
    perms.set_readonly(true);
    fs::set_permissions(&log, perms).unwrap();
    let out = append(root).output().unwrap();
    fs::set_permissions(&log, original).unwrap();
    assert!(!out.status.success());
    assert_eq!(fs::read(log).unwrap(), b"retain");
}

#[cfg(unix)]
#[test]
fn configured_parent_and_leaf_links_cannot_redirect_appends() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let root = dir.path();
    symlink(outside.path(), root.join("redirect")).unwrap();
    configure(root, Path::new("redirect/nested/log.md"));
    assert!(!append(root).output().unwrap().status.success());
    assert!(!outside.path().join("nested").exists());
    let target = outside.path().join("log.md");
    symlink(&target, root.join("log.md")).unwrap();
    configure(root, Path::new("log.md"));
    assert!(!append(root).output().unwrap().status.success());
    assert!(!target.exists());
    fs::write(&target, b"retain").unwrap();
    assert!(!append(root).output().unwrap().status.success());
    assert_eq!(fs::read(&target).unwrap(), b"retain");
}

#[test]
fn checkpoint_cannot_replace_its_own_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let config = root.join(".recur/config.toml");
    configure(root, Path::new(".recur/config.toml"));
    let original = fs::read(&config).unwrap();
    assert!(!append(root).output().unwrap().status.success());
    assert!(!append(root)
        .arg("--file")
        .arg(&config)
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(fs::read(config).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn configured_local_log_link_survives_init_and_append() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let log = root.join("history.md");
    fs::write(&log, "previous").unwrap();
    let link = root.join(".recur/checkpoints.md");
    configure(root, Path::new(".recur/checkpoints.md"));
    symlink(&log, &link).unwrap();
    assert!(Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .arg("init")
        .output()
        .unwrap()
        .status
        .success());
    let out = append(root)
        .args(["--checkpoint-id", "linked"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(link.is_symlink());
    let content = fs::read_to_string(log).unwrap();
    assert!(content.starts_with("previous\n"));
    assert!(content.contains("### linked\n"));
}
