use assert_cmd::Command;
use std::fs;
use std::path::PathBuf;

#[test]
fn multiple_separator_path_selection_reads_stdin_once_and_deduplicates() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["main.alpha_part.md", "main.beta.md", "elsewhere.md"] {
        fs::write(dir.path().join(name), "fixture").unwrap();
    }
    let mut files = Command::new(env!("CARGO_BIN_EXE_recur"));
    let output = files
        .current_dir(dir.path())
        .args([
            "files", "main.**", "--paths", "--stdin", "--sep", "_", "--sep", ".",
        ])
        .write_stdin("main.beta.md\nmain.alpha_part.md\nmain.beta.md\nelsewhere.md\n")
        .assert()
        .success()
        .stderr("")
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["main.alpha_part.md", "main.beta.md"]
    );
}

#[test]
fn path_stream_preserves_selected_paths_and_rejects_display_flags() {
    let dir = tempfile::tempdir().unwrap();
    let docs = dir.path().join("planning space");
    fs::create_dir(&docs).unwrap();
    let expected = docs.join("main.café.todo.md");
    fs::write(&expected, "fixture").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_recur"))
        .args(["files", "**.todo", "--paths", "--color", "-d"])
        .arg(&docs)
        .assert()
        .success()
        .stderr("")
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(
        text.lines().map(PathBuf::from).collect::<Vec<_>>(),
        [expected]
    );

    for extra in [
        vec!["--json"],
        vec!["--count"],
        vec!["--show-sep"],
        vec!["--sep-replace-default", "_"],
    ] {
        Command::new(env!("CARGO_BIN_EXE_recur"))
            .current_dir(dir.path())
            .args(["files", "**", "--paths"])
            .args(extra)
            .assert()
            .code(2)
            .stdout("");
    }
    Command::new(env!("CARGO_BIN_EXE_recur"))
        .current_dir(dir.path())
        .args(["--json", "files", "**", "--paths"])
        .assert()
        .code(2)
        .stdout("");
}
