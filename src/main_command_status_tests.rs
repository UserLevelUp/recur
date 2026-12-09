use super::*;
use tempfile::{tempdir, TempDir};

fn fixture(names: &[&str], config: Option<&str>) -> TempDir {
    let dir = tempdir().unwrap();
    for name in names {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, [0xff, 0x00]).unwrap();
    }
    if let Some(config) = config {
        fs::create_dir_all(dir.path().join(".recur")).unwrap();
        fs::write(dir.path().join(".recur/config.toml"), config).unwrap();
    }
    dir
}

fn query(dir: &Path) -> Args {
    Args {
        dir: Some(dir.to_owned()),
        ..Args::default()
    }
}

mod vocabulary {
    use super::*;

    #[test]
    fn unconfigured_fallback_and_observed_endings() {
        let root = fixture(
            &[
                "book.todo.md",
                "book.odd.md",
                "README.md",
                "picture.complete.jpg",
            ],
            None,
        );
        let args = query(root.path());
        assert_eq!(overview(&args).unwrap()["record_count"], 1);
        fs::create_dir(root.path().join("status")).unwrap();
        fs::write(root.path().join("status/book.recurring.md"), "").unwrap();
        let view = overview(&args).unwrap();
        assert_eq!(view["record_count"], 1);
        assert_eq!(view["rows"][0]["markers"][0]["source"], "observed_ending");
        assert_eq!(view["rows"][0]["subject_segments"], json!(["book"]));
    }

    #[test]
    fn literal_compound_and_ambiguous_classification() {
        let root = fixture(&["records/main_sound_a_open.md","records/main_sound_b_needs_open.md",
            "records/main_art_done.md","records/main_art_recurring.md","records/main_art_review.md"],
            Some("[status]\ndir='records'\nsep='_'\ncurrent_suffix='_open.md'\ntodo_suffix='_needs_open.md'\n[warp.suffixes]\nactive=['done','review']\ncomplete=['done']\n"));
        let mut args = query(root.path());
        let data = overview(&args).unwrap();
        assert_eq!(data["record_count"], 5);
        assert_eq!(data["rows"][0]["subject"], "main_sound");
        assert_eq!(
            data["rows"][0]["markers"][0],
            json!({"marker":"needs_open","classification":"todo","count":1,"source":"status.todo_suffix"})
        );
        assert_eq!(data["diagnostics"][0]["code"], "ambiguous_marker");
        let markers = data["rows"][1]["markers"].as_array().unwrap();
        assert_eq!(markers[0]["classification"], "ambiguous");
        assert_eq!(markers[2]["source"], "warp.suffixes.active");
        args.marker = Some("needs_open".into());
        assert_eq!(overview(&args).unwrap()["record_count"], 1);
        let clash = fixture(
            &["item.open.md"],
            Some("[status]\ncurrent_suffix='.open.md'\ntodo_suffix='.open.md'\n"),
        );
        let view = overview(&query(clash.path())).unwrap();
        assert_eq!(view["record_count"], 1);
        assert_eq!(view["rows"][0]["markers"][0]["classification"], "ambiguous");
    }

    #[test]
    fn explicit_boundaries_and_missing_lane() {
        let root = fixture(
            &[
                "records/inner/main.a.ready.md",
                "records/main.b.pending.md",
                "other/main.c.todo.md",
                "other/main.d.misc.md",
            ],
            Some("[status]\ndir='records'\nsep='.'\n"),
        );
        let nested = overview(&query(&root.path().join("records/inner"))).unwrap();
        assert_eq!(nested["record_count"], 1);
        assert_eq!(nested["rows"][0]["sample_path"], "main.a.ready.md");
        let other = overview(&query(&root.path().join("other"))).unwrap();
        assert_eq!(other["record_count"], 1);
        assert_eq!(other["scope"]["designated_status_lane"], false);
        fs::rename(root.path().join("records"), root.path().join("moved")).unwrap();
        let missing = overview(&query(root.path())).unwrap();
        assert_eq!(missing["coverage"]["complete"], false);
        assert_eq!(missing["diagnostics"][0]["code"], "status_lane_unavailable");
        assert_eq!(missing["record_count"], 0);
    }
}

mod inventory {
    use super::*;

    #[test]
    fn filters_and_attention_order_before_presentation() {
        let root = fixture(
            &[
                "main.sound.z.todo.md",
                "main.sound.a.complete.md",
                "main.soundtrack.x.todo.md",
                "art.todo.md",
                "main.todo.md",
            ],
            None,
        );
        let mut args = query(root.path());
        let view = overview(&args).unwrap();
        let row = &view["rows"][0];
        assert_eq!(row["subject"], "main.sound");
        assert_eq!(row["sample_path"], "main.sound.z.todo.md");
        let short = view["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["subject"] == "main")
            .unwrap();
        assert!(short["next_argv"]
            .as_array()
            .unwrap()
            .contains(&json!("--exact-group")));
        args.subject = Some("main".into());
        args.exact_group = true;
        assert_eq!(overview(&args).unwrap()["record_count"], 1);
        args.exact_group = false;
        args.subject = Some("main.sound".into());
        args.marker = Some("todo".into());
        assert_eq!(overview(&args).unwrap()["record_count"], 1);
        args.marker = Some("TODO".into());
        assert_eq!(overview(&args).unwrap()["record_count"], 0);
    }

    #[test]
    fn omissions_excluded_noise_and_partial_empty() {
        let root = fixture(&[], None);
        let args = query(root.path());
        for i in (0..8).rev() {
            fs::write(root.path().join(format!("s{i}.todo.md")), [0xff]).unwrap();
        }
        let target = root.path().join("target");
        fs::create_dir(&target).unwrap();
        let before = overview(&args).unwrap();
        for i in 0..2000 {
            fs::write(target.join(format!("n{i}.todo.md")), []).unwrap();
        }
        assert_eq!(overview(&args).unwrap(), before);
        assert_eq!(before["coverage"]["artifact_body_reads"], 0);
        assert_eq!(
            before["presentation"],
            json!({"total":8,"shown":6,"omitted":2})
        );
        assert_eq!(
            overview(&Args {
                all: true,
                ..query(root.path())
            })
            .unwrap()["rows"]
                .as_array()
                .unwrap()
                .len(),
            8
        );
        let limited = overview(&Args {
            max_entries: Some(2),
            ..query(root.path())
        })
        .unwrap();
        assert_eq!(limited["record_count"], 0);
        assert_eq!(limited["coverage"]["complete"], false);
        assert_eq!(limited["diagnostics"][0]["path"], ".");
        assert_eq!(limited["coverage"]["entries_visited"], 2);
    }

    #[test]
    fn read_failure_reports_partial() {
        let root = fixture(&[], None);
        let mut scope = Scope::resolve(root.path(), None).unwrap();
        scope.root = scope.root.join("vanished");
        let (rows, coverage, diagnostics) = scan(&scope, 3);
        assert!(rows.is_empty());
        assert!(!coverage.complete);
        assert_eq!(diagnostics.first().unwrap().code, "unreadable_directory");
    }

    #[cfg(windows)]
    #[test]
    fn counts_files_even_when_body_reads_are_denied() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = fixture(&["proof.current.md"], None);
        let path = root.path().join("proof.current.md");
        let _exclusive = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert!(fs::read(&path).is_err());
        let view = overview(&query(root.path())).unwrap();
        assert_eq!(view["record_count"], 1);
        assert_eq!(view["coverage"]["complete"], true);
    }
}
