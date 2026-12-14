//! Regression coverage for the project-write boundary in core init.
use std::{fs, path::Path, process::Command};

fn init(root: &Path, flags: &[&str], expected: bool) {
    let out = Command::new(env!("CARGO_BIN_EXE_recur"))
        .args(["init", "--json", "-d"])
        .arg(root)
        .args(flags)
        .output()
        .unwrap();
    assert_eq!(
        out.status.success(),
        expected,
        "flags={flags:?}, stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    if expected {
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap();
    }
}

#[test]
fn fresh_init_is_local_and_force_preserves_history_and_hard_link_aliases() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("new project");
    init(&root, &[], true);
    let config = root.join(".recur/config.toml");
    let log = root.join(".recur/checkpoints.md");
    let alias = temp.path().join("prior.toml");
    fs::write(&config, [0xff]).unwrap();
    fs::hard_link(&config, &alias).unwrap();
    fs::write(&log, b"prior history\n").unwrap();
    init(&root, &["--force"], true);
    assert_eq!(fs::read(alias).unwrap(), [0xff]);
    assert!(fs::read_to_string(&config)
        .unwrap()
        .contains("[checkpoint]"));
    init(&root, &[], true);
    assert_eq!(fs::read(log).unwrap(), b"prior history\n");
}

#[test]
fn invalid_checkpoint_is_rejected_before_config_changes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join(".recur/checkpoints.md")).unwrap();
    let config = root.join(".recur/config.toml");
    init(root, &[], false);
    assert!(!config.exists());
    fs::write(&config, "# preserve this\n").unwrap();
    for flags in [&[][..], &["--force"][..]] {
        init(root, flags, false);
        assert_eq!(fs::read_to_string(&config).unwrap(), "# preserve this\n");
    }
}

#[test]
fn analysis_is_read_only_and_a_config_directory_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    init(root, &["--analyze"], true);
    assert!(!root.join(".recur").exists());
    fs::create_dir_all(root.join(".recur/config.toml")).unwrap();
    for flags in [&[][..], &["--force"][..], &["--analyze"][..]] {
        init(root, flags, false);
    }
    assert!(!root.join(".recur/checkpoints.md").exists());
}

#[cfg(unix)]
#[test]
fn linked_vault_config_and_checkpoints_stay_inside_the_project() {
    use std::os::unix::fs::symlink;
    for name in [".recur", ".recur/config.toml", ".recur/checkpoints.md"] {
        for missing in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("project");
            let target = dir.path().join("outside");
            let link = root.join(name);
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            if !missing {
                if name == ".recur" {
                    fs::create_dir(&target).unwrap();
                } else {
                    fs::write(&target, "# outside\n").unwrap();
                }
            }
            symlink(&target, &link).unwrap();
            init(&root, &[], false);
            init(&root, &["--force"], false);
            if name != ".recur/checkpoints.md" {
                init(&root, &["--analyze"], false);
            }
            assert!(link.is_symlink());
            if missing {
                assert!(!target.exists());
            } else if name == ".recur" {
                assert_eq!(fs::read_dir(target).unwrap().count(), 0);
            } else {
                assert_eq!(fs::read_to_string(target).unwrap(), "# outside\n");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn preserve_local_config_links_but_reject_a_shared_checkpoint_target() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let config = root.join(".recur/config.toml");
    let settings = root.join("settings.toml");
    let log = root.join(".recur/checkpoints.md");
    fs::create_dir(root.join(".recur")).unwrap();
    fs::write(&settings, "# local\n[custom]\nvalue = 42\n").unwrap();
    symlink(&settings, &config).unwrap();
    init(root, &[], true);
    assert!(config.is_symlink());
    let original = fs::read(&settings).unwrap();
    let doc = std::str::from_utf8(&original)
        .unwrap()
        .parse::<toml::Value>()
        .unwrap();
    assert_eq!(doc["custom"]["value"].as_integer(), Some(42));
    assert!(doc["reveal"]["skills"].is_table());
    fs::remove_file(&log).unwrap();
    symlink(&settings, &log).unwrap();
    init(root, &["--force"], false);
    assert_eq!(fs::read(settings).unwrap(), original);
}
