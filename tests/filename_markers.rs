use assert_cmd::Command;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
use tempfile::tempdir;

fn invoke(root: &Path, args: &[&str], stdin: Option<&str>) -> String {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_recur"));
    cmd.current_dir(root).args(args);
    if let Some(input) = stdin {
        cmd.write_stdin(input);
    }
    String::from_utf8(
        cmd.assert()
            .success()
            .stderr("")
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap()
}

fn json(root: &Path, args: &[&str]) -> Value {
    serde_json::from_str(&invoke(root, args, None)).unwrap()
}

fn paths(tree: &Value) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    if let Some(name) = tree["path"].as_str() {
        result.insert(
            Path::new(name)
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned(),
        );
    }
    for child in tree["children"].as_array().into_iter().flatten() {
        result.extend(paths(child));
    }
    result
}

#[test]
fn marker_filters_files_and_both_tree_views_before_counting() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    for name in [
        "main.audio.todo.md",
        "main.art.todo.txt",
        "main.foo.todo.notes.md",
        "main.art.notodo.md",
        "other.TODO.md",
    ] {
        fs::write(root.join(name), []).unwrap();
    }
    assert_eq!(
        invoke(root, &["files", "--marker", "todo", "--count"], None).trim(),
        "2 files"
    );
    assert_eq!(
        invoke(
            root,
            &[
                "files",
                "main.audio.**",
                "--marker",
                "todo",
                "--ext",
                "md",
                "--count"
            ],
            None
        )
        .trim(),
        "1 files"
    );
    let prefixes = json(root, &["tree", "--marker", "todo", "--count", "--json"]);
    assert_eq!(prefixes["marker"], "todo");
    assert_eq!(prefixes["counts"]["valid_files"], 2);
    assert_eq!(prefixes["prefixes"][0]["name"], "main");
    let nested = json(
        root,
        &[
            "tree",
            "main",
            "--pre",
            "--marker",
            "todo",
            "--show-dirs",
            "--json",
        ],
    );
    assert_eq!(nested["prefixes"].as_array().unwrap().len(), 2);
    let tree = json(root, &["tree", "main", "--marker", "todo", "--json"]);
    assert_eq!(
        paths(&tree),
        BTreeSet::from(["main.audio.todo.md".into(), "main.art.todo.txt".into()])
    );
    assert_eq!(
        json(root, &["tree", "--marker", "absent", "--json"])["counts"]["valid_files"],
        0
    );
    Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .arg("files")
        .assert()
        .code(2);
    Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(root)
        .args(["files", "--marker", "absent", "--count"])
        .assert()
        .code(1)
        .stdout("0 files\n");
}

#[test]
fn configured_compound_marker_is_exact_across_queries_and_stdin() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(".recur")).unwrap();
    fs::create_dir(root.join("records")).unwrap();
    fs::write(root.join(".recur/config.toml"),"[status]\ndir='records'\nsep='_'\ncurrent_suffix='_open.md'\ntodo_suffix='_needs_open.md'\n").unwrap();
    for name in [
        "main_sound_a_open.md",
        "main_sound_b_needs_open.md",
        "main_sound_x_open_notes.md",
    ] {
        fs::write(root.join("records").join(name), []).unwrap();
    }
    assert_eq!(
        json(root, &["status", "--marker", "open", "--json"])["record_count"],
        1
    );
    for (marker, expected) in [
        ("open", "main_sound_a_open.md"),
        ("needs_open", "main_sound_b_needs_open.md"),
    ] {
        let names = json(root, &["files", "--marker", marker, "--json"]);
        let rows = names.as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert!(Path::new(rows[0].as_str().unwrap()).ends_with(expected));
        let across_lanes = json(
            root,
            &["files", "main.sound.**", "--marker", marker, "--json"],
        );
        assert_eq!(across_lanes.as_array().unwrap().len(), 1);
        let scoped = json(
            root,
            &[
                "files",
                "main_sound_**",
                "--marker",
                marker,
                "-d",
                "records",
                "--json",
            ],
        );
        assert_eq!(scoped.as_array().unwrap().len(), 1);
        let p = json(root, &["tree", "--marker", marker, "--json"]);
        assert_eq!(p["counts"]["valid_files"], 1);
        assert_eq!(
            paths(&json(
                root,
                &["tree", "main.sound", "--marker", marker, "--json"]
            )),
            BTreeSet::from([expected.into()])
        );
    }
    let normalized = json(
        root,
        &[
            "files",
            "main.sound.**",
            "--marker",
            "open",
            "--sep-replace-default",
            ".",
            "--json",
        ],
    );
    assert!(Path::new(normalized[0].as_str().unwrap()).ends_with("main.sound.a.open.md"));
    let stream = "records/main_sound_a_open.md\nrecords/main_sound_b_needs_open.md\n";
    let filtered = invoke(
        root,
        &[
            "files", "--stdin", "--paths", "--sep", ".", "--sep", "_", "--marker", "open",
        ],
        Some(stream),
    );
    assert_eq!(filtered.lines().count(), 1);
    assert!(PathBuf::from(filtered.trim()).ends_with("main_sound_a_open.md"));
    let selected = invoke(
        root,
        &["tree", "--stdin", "--marker", "needs_open", "--json"],
        Some(stream),
    );
    assert_eq!(
        serde_json::from_str::<Value>(&selected).unwrap()["counts"]["valid_files"],
        1
    );
}

#[test]
fn merge_of_marker_layers_replays_a_recorded_transition() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    for name in [
        "main.mix.todo.md",
        "main.art.complete.md",
        "main.other.future.md",
    ] {
        fs::write(root.join(name), "fixture").unwrap();
    }
    let frame = || {
        let mut inputs = String::new();
        for marker in ["todo", "complete"] {
            let tree = invoke(root, &["tree", "main", "--marker", marker, "--json"], None);
            inputs.push_str(&tree);
            inputs.push('\n');
        }
        serde_json::from_str::<Value>(&invoke(
            root,
            &[
                "merge", "--stdin", "--base", "main", "--sep", ".", "--sep", ".", "--json",
            ],
            Some(&inputs),
        ))
        .unwrap()
    };
    let before = paths(&frame());
    fs::rename(
        root.join("main.mix.todo.md"),
        root.join("main.mix.complete.md"),
    )
    .unwrap();
    fs::write(root.join("main.lights.todo.md"), "fixture").unwrap();
    let after = paths(&frame());
    assert_eq!(
        before,
        BTreeSet::from(["main.mix.todo.md".into(), "main.art.complete.md".into()])
    );
    assert_eq!(
        after.difference(&before).cloned().collect::<Vec<_>>(),
        ["main.lights.todo.md", "main.mix.complete.md"]
    );
    assert_eq!(
        before.difference(&after).cloned().collect::<Vec<_>>(),
        ["main.mix.todo.md"]
    );
}
