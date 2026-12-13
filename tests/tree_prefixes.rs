// defines: main.command.tree.prefixes.verification
// consumer: main.command.tree.prefixes
use assert_cmd::Command;
use serde_json::Value;
use std::{fs, path::Path};

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "main.md",
        "main.command.tree.readme.md",
        "main.command.tree.readme.jl",
        "main.command.trace.readme.md",
        "main.lang.query.readme.md",
        "demo.blackjack.current.md",
        "skippy.persona.current.md",
        "mainly.other.md",
        "main..fixture.md",
    ] {
        fs::write(dir.path().join(name), "fixture\n").unwrap();
    }
    dir
}

fn query(root: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .arg("tree")
        .args(args)
        .arg("--json")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    serde_json::from_slice(&out).unwrap()
}

fn row<'a>(report: &'a Value, name: &str) -> &'a Value {
    report["prefixes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .unwrap()
}

#[test]
fn roots_alias_counts_and_segment_exact_drilldown() {
    let dir = fixture();
    let root = dir.path();
    let a = query(root, &["--prefixes"]);
    assert_eq!(a, query(root, &["--pre"]));
    assert_eq!(a, query(root, &[]));
    assert_eq!(
        query(root, &["--show-dirs"]),
        query(root, &["--pre", "--show-dirs"])
    );
    assert_eq!(a["schema"], "recur-tree-prefixes-v1");
    assert_eq!(a["base"], Value::Null);
    assert_eq!(a["counts"]["valid_files"], 8);
    assert_eq!(a["counts"]["invalid_files"], 1);
    assert_eq!(a["coverage"]["complete"], false);
    assert_eq!(
        a["prefixes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["demo", "main", "mainly", "skippy"]
    );
    assert_eq!(row(&a, "main")["file_count"], 5);
    assert_eq!(row(&a, "main")["share_percent"], 62.5);
    assert_eq!(row(&a, "main")["segments"], serde_json::json!(["main"]));
    let b = query(root, &["main", "--pre", "--count"]);
    assert_eq!(b["base_segments"], serde_json::json!(["main"]));
    assert_eq!(b["counts"]["base_files"], 1);
    assert_eq!(b["counts"]["valid_files"], 5);
    assert_eq!(b["prefixes"].as_array().unwrap().len(), 2);
    assert_eq!(row(&b, "command")["file_count"], 3);
    assert_eq!(row(&b, "command")["share_percent"], 60.0);
    assert_eq!(row(&b, "lang")["share_percent"], 20.0);
    assert!(b["prefixes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| !r["name"].as_str().unwrap().is_empty()));
    let c = query(root, &["main.command", "--pre"]);
    assert_eq!(row(&c, "tree")["file_count"], 2);
    assert_eq!(
        row(&c, "tree")["segments"],
        serde_json::json!(["main", "command", "tree"])
    );
    assert_eq!(row(&c, "tree")["prefix"], "main.command.tree");
    assert!(row(&c, "tree").get("locations").is_none());
}

#[test]
fn empty_terminal_missing_and_invalid_inputs() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        query(dir.path(), &["--pre"])["prefixes"],
        serde_json::json!([])
    );
    fs::write(dir.path().join("main.md"), "base").unwrap();
    let a = query(dir.path(), &["main", "--pre"]);
    assert_eq!(a["counts"]["base_files"], 1);
    assert_eq!(a["prefixes"], serde_json::json!([]));
    assert_eq!(
        query(dir.path(), &["absent", "--pre"])["counts"]["valid_files"],
        0
    );
    for args in [
        vec!["tree", "**", "--pre"],
        vec!["tree", "main..x", "--pre"],
        vec!["tree", "main", "--show-dirs"],
        vec!["tree", "--pre", "-d", "absent"],
    ] {
        Command::new(env!("CARGO_BIN_EXE_recur"))
            .current_dir(dir.path())
            .args(args)
            .assert()
            .code(2);
    }
    fs::create_dir(dir.path().join(".recur")).unwrap();
    fs::write(dir.path().join(".recur/config.toml"), "invalid = [").unwrap();
    Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(dir.path())
        .args(["tree", "--pre"])
        .assert()
        .code(2);
}

#[test]
fn configured_locations_separator_sources_and_override() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for name in ["docs", "src", "src/nested", ".recur"] {
        fs::create_dir_all(root.join(name)).unwrap();
    }
    fs::write(root.join(".recur/config.toml"), "[docs]\ndir='docs'\nsep='.'\n[src]\ndir='src'\nsep='_'\n[nested]\ndir='src/nested'\nsep='-'\n").unwrap();
    for name in [
        "docs/main.command.tree.md",
        "src/main_command_tree.rs",
        "src/nested/main-command-tree.rs",
    ] {
        fs::write(root.join(name), "test").unwrap();
    }
    let a = query(root, &["main", "--pre", "--show-dirs", "--show-sep"]);
    let command = row(&a, "command");
    assert_eq!(command["file_count"], 3);
    let locs = command["locations"].as_array().unwrap();
    assert_eq!(
        locs.iter()
            .map(|l| l["directory"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["docs", "src", "src/nested"]
    );
    for (location, sep) in locs.iter().zip([".", "_", "-"]) {
        assert_eq!(location["file_count"], 1);
        assert_eq!(location["separators"][0]["separator"], sep);
        assert_eq!(location["separators"][0]["origin"], "config");
        assert!(location["separators"][0]["config_path"]
            .as_str()
            .unwrap()
            .ends_with(".recur/config.toml"));
    }
    let b = query(root, &["main", "--pre", "--sep", ".", "--show-dirs"]);
    assert_eq!(row(&b, "command")["file_count"], 1);
    assert_eq!(row(&b, "command")["separators"][0]["origin"], "cli");
    let c = query(
        &root.join("src"),
        &["main_command", "--pre", "--sep-replace-default", ":"],
    );
    assert_eq!(c["base_segments"], serde_json::json!(["main", "command"]));
    assert_eq!(row(&c, "tree")["prefix"], "main:command:tree");
    assert_eq!(
        row(&c, "tree")["segments"],
        serde_json::json!(["main", "command", "tree"])
    );
}

#[test]
fn stdin_scope_duplicates_missing_and_overlapping_interpretations() {
    let dir = fixture();
    let root = dir.path();
    let output = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .args(["tree", "--pre", "--stdin", "--show-dirs", "--json"])
        .write_stdin("main.command.tree.readme.md\nmain.command.tree.readme.md\nmissing.md\n")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let a: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(a["counts"]["valid_files"], 1);
    assert_eq!(row(&a, "main")["locations"][0]["directory"], ".");
    assert_eq!(a["coverage"]["complete"], false);
    assert!(a["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["code"] == "input_unavailable"));
    let b = query(root, &["--pre", "--sep", ".", "--sep", "_"]);
    assert_eq!(b["coverage"]["overlapping_rows"], true);
    assert_eq!(b["counts"]["valid_files"], 9); // malformed dotted name is valid under underscore
    assert_eq!(row(&b, "main")["file_count"], 5);
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("foreign.md"), "outside").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .args(["tree", "--pre", "--stdin", "--json"])
        .write_stdin(format!("{}\n", outside.path().join("foreign.md").display()))
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let c: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(c["counts"]["valid_files"], 0);
    assert_eq!(c["coverage"]["complete"], false);
}

#[test]
fn depth_scope_diagnostics_and_piped_output() {
    let dir = fixture();
    let root = dir.path();
    fs::create_dir(root.join("nested")).unwrap();
    fs::write(root.join("nested/main.extra.current.md"), "nested").unwrap();
    let a = query(root, &["main", "--pre", "--depth", "1"]);
    assert!(!a["prefixes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["name"] == "extra"));
    assert_eq!(a["max_depth"], 1);
    let b = query(&root.join("nested"), &["main", "--pre"]);
    assert_eq!(b["counts"]["valid_files"], 1);
    let out = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .args(["tree", "--pre", "--ascii", "--count"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        serde_json::from_slice::<Value>(&out).unwrap()["schema"],
        "recur-tree-prefixes-v1"
    );
    let help = Command::new(env!("CARGO_BIN_EXE_recur"))
        .args(["tree", "--help"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let help = String::from_utf8(help).unwrap();
    for word in ["--prefixes", "--pre", "--show-dirs", "filesystem"] {
        assert!(help.contains(word), "{help}");
    }
    fs::write(root.join("main.end..md"), "bad").unwrap();
    let c = query(root, &["main", "--pre"]);
    assert_eq!(c["counts"]["invalid_files"], 2);
}

#[test]
fn changed_path_example_in_help_uses_the_root_inventory() {
    let dir = fixture();
    let help = Command::new(env!("CARGO_BIN_EXE_recur"))
        .args(["tree", "--help"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let help = String::from_utf8(help).unwrap();
    assert!(help.contains("git diff --name-only | recur tree --stdin --count"));
    assert!(!help.contains("recur tree \"**\" --stdin"));
    let output = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(dir.path())
        .args(["tree", "--stdin", "--count"])
        .write_stdin("main.command.tree.readme.md\n")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let result: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(result["coverage"]["complete"], true);
    assert_eq!(row(&result, "main")["file_count"], 1);
}

#[test]
fn ending_selection_roundtrip_and_no_query_writes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for name in [
        "main.task.complete.md",
        "main.task.completed.md",
        "main.task.incomplete.md",
        "main.task.completedness.md",
        "main.task.complete.notes.md",
    ] {
        fs::write(root.join(name), "test").unwrap();
    }
    let before: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    let mut selected = Vec::new();
    for pattern in ["**.complete", "**.completed"] {
        let out = Command::new(env!("CARGO_BIN_EXE_recur"))
            .current_dir(root)
            .args(["files", pattern, "--json"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let paths: Vec<String> = serde_json::from_slice(&out).unwrap();
        assert_eq!(paths.len(), 1);
        selected.extend(paths);
    }
    let out = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .args(["tree", "--pre", "--stdin", "--json"])
        .write_stdin(selected.join("\n"))
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let a: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(row(&a, "main")["file_count"], 2);
    let mut after: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    after.sort();
    let mut before = before;
    before.sort();
    assert_eq!(before, after);
    for p in before {
        assert_eq!(fs::read_to_string(p).unwrap(), "test");
    }
}

#[test]
fn literal_segments_survive_display_normalization_and_stdin_depth() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("nested")).unwrap();
    fs::write(root.join("part.with.dot_leaf.rs"), "fixture").unwrap();
    fs::write(root.join("_empty.rs"), "malformed").unwrap();
    fs::write(root.join("nested/part.with.dot_other.rs"), "nested").unwrap();
    let a = query(root, &["--pre", "--sep", "_", "--sep-replace-default", "."]);
    assert_eq!(
        row(&a, "part.with.dot")["segments"],
        serde_json::json!(["part.with.dot"])
    );
    assert_eq!(a["counts"]["invalid_files"], 1);
    let b = query(root, &["part.with.dot", "--pre", "--sep", "_"]);
    assert_eq!(b["base_segments"], serde_json::json!(["part.with.dot"]));
    assert_eq!(
        row(&b, "leaf")["segments"],
        serde_json::json!(["part.with.dot", "leaf"])
    );
    let out = Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .args(["tree", "--pre", "--stdin", "--depth", "1", "--json"])
        .write_stdin("nested/part.with.dot_other.rs\n")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let c: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(c["counts"]["valid_files"], 0);
    assert_eq!(c["coverage"]["complete"], true);
}

#[test]
fn downstream_reader_can_close_before_tree_output() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let dir = fixture();
    for args in [vec!["tree", "--stdin"], vec!["tree", "main", "--stdin"]] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_recur"))
            .current_dir(dir.path())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Close the output reader while the child is still waiting for input.
        drop(child.stdout.take());
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"main.command.tree.readme.md\n")
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
    }
}
