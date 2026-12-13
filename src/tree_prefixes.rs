//! Condensed filename organization, separate from legacy recursive rendering.
//! defines: main.command.tree.prefixes
use crate::filename_marker::MarkerFilter;
use crate::project_config::{load_nearest, RecurConfig};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub struct PrefixOptions {
    pub root: PathBuf,
    pub base: Option<String>,
    /// Empty means configured per-directory policy, otherwise explicit CLI rules.
    pub separators: Vec<char>,
    pub display_separator: Option<char>,
    pub max_depth: Option<usize>,
    pub show_dirs: bool,
}

#[derive(Default)]
struct Group {
    files: BTreeSet<PathBuf>,
    origins: BTreeMap<String, Value>,
    locations: BTreeMap<String, Group>,
    has_children: bool,
}

fn portable(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    if let Some(unc) = text.strip_prefix("//?/UNC/") {
        format!("//{unc}")
    } else {
        text.strip_prefix("//?/").unwrap_or(&text).to_owned()
    }
}

fn provenance(
    sep: char,
    config: Option<&RecurConfig>,
    parent: &Path,
    explicit: bool,
    marker: Option<&MarkerFilter>,
) -> Value {
    if explicit {
        return json!({"separator":sep,"origin":"cli","config_path":null,"lane":null});
    }
    if let Some((config, lane)) = marker.and_then(|m| m.status_separator_source(parent)) {
        return json!({"separator":sep,"origin":"config","config_path":portable(config),
            "lane":"status","directory":portable(lane)});
    }
    if let Some(config) = config {
        // Reuse the same most-specific directory rule as configured tree.
        let lane = config
            .lanes
            .iter()
            .filter(|lane| {
                let directory = config.project_root.join(&lane.dir);
                parent.starts_with(directory) && lane.sep == sep
            })
            .max_by_key(|lane| lane.dir.components().count());
        if let Some(lane) = lane {
            return json!({"separator":sep,"origin":"config",
                "config_path":portable(&config.config_path),"lane":lane.name,
                "directory":portable(&lane.dir)});
        }
    }
    json!({"separator":sep,"origin":"default","config_path":null,"lane":null})
}

fn add(group: &mut Group, path: &Path, origin: &Value) {
    group.files.insert(path.to_path_buf());
    group.origins.insert(origin.to_string(), origin.clone());
}

fn walk_candidates<I>(entries: I, diagnostics: &mut Vec<Value>) -> Vec<PathBuf>
where
    I: IntoIterator<Item = std::result::Result<walkdir::DirEntry, walkdir::Error>>,
{
    let mut paths = Vec::new();
    for entry in entries {
        match entry {
            // Preserve FileSearcher's name/hidden-entry selection. In particular,
            // do not introduce generated-directory exclusions in this new view.
            Ok(entry) if entry.file_type().is_file() => paths.push(entry.into_path()),
            Ok(_) => (),
            Err(error) => diagnostics.push(json!({"code":"walk_error",
                "path":error.path().map(portable),"message":error.to_string()})),
        }
    }
    paths
}

/// Inspect names and metadata only; no file contents, source instructions or writes.
pub fn collect(options: &PrefixOptions, input: Option<Vec<PathBuf>>) -> Result<Value> {
    collect_with_marker(options, input, None)
}

pub fn collect_with_marker(
    options: &PrefixOptions,
    input: Option<Vec<PathBuf>>,
    marker: Option<&MarkerFilter>,
) -> Result<Value> {
    let root =
        std::fs::canonicalize(&options.root).context("cannot access requested prefix root")?;
    ensure!(root.is_dir(), "prefix root must be a directory");
    // Canonicalizing before lookup also makes provenance and containment consistent
    // for relative roots, `..`, and explicitly selected directory links.
    let config = load_nearest(&root)?;
    let query_separator = options.separators.first().copied().unwrap_or_else(|| {
        if options.base.as_ref().is_some_and(|s| s.contains('.')) {
            '.'
        } else {
            let sep = config
                .as_ref()
                .and_then(|c| c.separator_for_dir(&root))
                .unwrap_or('.');
            marker.map_or(sep, |m| m.separator(&root, sep))
        }
    });
    let display_separator = options.display_separator.unwrap_or(query_separator);
    let base: Vec<String> = match &options.base {
        Some(base) => {
            ensure!(
                !base.contains(['*', '?']),
                "prefix BASE must be literal; omit BASE to list roots"
            );
            let parts: Vec<_> = base.split(query_separator).map(str::to_owned).collect();
            ensure!(
                parts.iter().all(|p| !p.is_empty()),
                "prefix BASE contains an empty segment"
            );
            parts
        }
        None => Vec::new(),
    };
    let mut diagnostics = Vec::new();
    let from_stdin = input.is_some();
    let candidates = if let Some(paths) = input {
        paths
    } else {
        let mut walker = walkdir::WalkDir::new(&root);
        if let Some(depth) = options.max_depth {
            walker = walker.max_depth(depth);
        }
        walk_candidates(walker, &mut diagnostics)
    };
    let mut unique = BTreeSet::new();
    let mut valid_files = BTreeSet::new();
    let mut invalid_files = BTreeSet::new();
    let mut base_files = BTreeSet::new();
    let mut groups: BTreeMap<Vec<String>, Group> = BTreeMap::new();
    let mut file_rows: BTreeMap<PathBuf, BTreeSet<Vec<String>>> = BTreeMap::new();
    for candidate in candidates {
        let path = match std::fs::canonicalize(&candidate) {
            Ok(path) if path.is_file() => path,
            _ => {
                diagnostics.push(json!({"code":"input_unavailable","path":portable(&candidate)}));
                continue;
            }
        };
        if !path.starts_with(&root) {
            diagnostics.push(json!({"code":"outside_root","path":portable(&candidate)}));
            continue;
        }
        let relative = path.strip_prefix(&root)?;
        if from_stdin
            && options
                .max_depth
                .is_some_and(|d| relative.components().count() > d)
        {
            continue;
        }
        if !unique.insert(path.clone()) {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            diagnostics.push(json!({"code":"invalid_utf8_name","path":portable(relative)}));
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        let parent = path.parent().unwrap_or(&root);
        let separators: BTreeSet<char> = if options.separators.is_empty() {
            [config
                .as_ref()
                .and_then(|c| c.separator_for_dir(parent))
                .unwrap_or('.')]
            .into()
        } else {
            options.separators.iter().copied().collect()
        };
        for sep in separators {
            let sep = marker.map_or(sep, |m| m.separator(parent, sep));
            if marker.is_some_and(|m| !m.matches(&path, sep)) {
                continue;
            }
            let parts: Vec<String> = stem.split(sep).map(str::to_owned).collect();
            if !parts.starts_with(&base) {
                continue;
            }
            if parts.iter().any(|p| p.is_empty()) {
                invalid_files.insert(path.clone());
                diagnostics.push(
                    json!({"code":"empty_segment","path":portable(relative),"separator":sep}),
                );
                continue;
            }
            valid_files.insert(path.clone());
            if parts.len() == base.len() {
                base_files.insert(path.clone());
                continue;
            }
            let chain = parts[..base.len() + 1].to_vec();
            file_rows
                .entry(path.clone())
                .or_default()
                .insert(chain.clone());
            let origin = provenance(
                sep,
                config.as_ref(),
                parent,
                !options.separators.is_empty(),
                marker,
            );
            let group = groups.entry(chain).or_default();
            group.has_children |= parts.len() > base.len() + 1;
            add(group, &path, &origin);
            if options.show_dirs {
                let directory = parent.strip_prefix(&root)?;
                let key = if directory.as_os_str().is_empty() {
                    ".".to_owned()
                } else {
                    portable(directory)
                };
                add(group.locations.entry(key).or_default(), &path, &origin);
            }
        }
    }
    // Invalid interpretations remain diagnostics; a valid alternate interpretation
    // keeps the physical file in the valid denominator, counted only once.
    invalid_files.retain(|p| !valid_files.contains(p));
    let prefixes: Vec<Value> = groups.into_iter().map(|(segments,g)| {
        let mut row = json!({"name":segments.last(),"prefix":segments.join(&display_separator.to_string()),
            "segments":segments,"file_count":g.files.len(),
            "share_percent":100.0*g.files.len() as f64/valid_files.len().max(1) as f64,
            "has_children":g.has_children,"separators":g.origins.into_values().collect::<Vec<_>>()});
        if options.show_dirs {
            row["locations"] = g.locations.into_iter().map(|(directory,l)|json!({
                "directory":directory,"file_count":l.files.len(),
                "separators":l.origins.into_values().collect::<Vec<_>>()
            })).collect::<Vec<_>>().into();
        }
        row
    }).collect();
    diagnostics.sort_by_key(Value::to_string);
    diagnostics.dedup();
    let mut report = json!({"schema":"recur-tree-prefixes-v1","root":portable(&root),
        "base":options.base.as_ref().map(|_|base.join(&display_separator.to_string())),
        "base_segments":base,"display_separator":display_separator,"query_separator":query_separator,"max_depth":options.max_depth,
        "prefixes":prefixes,"counts":{"valid_files":valid_files.len(),
            "base_files":base_files.len(),"invalid_files":invalid_files.len()},
        "coverage":{"complete":diagnostics.is_empty(),"input":if from_stdin {"stdin"}else{"filesystem"},
            "overlapping_rows":file_rows.values().any(|rows|rows.len()>1)},"diagnostics":diagnostics});
    if let Some(marker) = marker {
        report["marker"] = json!(marker.literal);
        report["explicit_separators"] = json!(options.separators);
    }
    Ok(report)
}

fn describe_origins(origins: &Value) -> String {
    origins
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            let sep = o["separator"].as_str().unwrap_or("?");
            match o["origin"].as_str() {
                Some("config") => format!(
                    "sep={sep:?} config {:?} lane {:?}",
                    o["config_path"].as_str().unwrap_or(""),
                    o["lane"].as_str().unwrap_or("")
                ),
                Some(origin) => format!("sep={sep:?} {origin}"),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Human formatting is also callable from tests; piping remains JSON at the CLI.
pub fn render(report: &Value, count: bool, show_sep: bool, unicode: bool) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Prefixes in {:?}; base segments: {}; filesystem depth: {}",
        report["root"].as_str().unwrap_or(""),
        report["base_segments"],
        report["max_depth"]
    );
    let rows = report["prefixes"].as_array().unwrap();
    for (i, row) in rows.iter().enumerate() {
        let branch = match (unicode, i + 1 == rows.len()) {
            (true, true) => "└─",
            (true, false) => "├─",
            (false, true) => "\\-",
            (false, false) => "+-",
        };
        let _ = write!(out, "{branch} {:?}", row["name"].as_str().unwrap_or(""));
        if count {
            let _ = write!(
                out,
                "  {} files ({:.1}%)",
                row["file_count"],
                row["share_percent"].as_f64().unwrap_or(0.0)
            );
        }
        if show_sep {
            let _ = write!(out, "  {}", describe_origins(&row["separators"]));
        }
        out.push('\n');
        if let Some(locations) = row.get("locations").and_then(Value::as_array) {
            for l in locations {
                let _ = write!(
                    out,
                    "    {:?}  {} files",
                    l["directory"].as_str().unwrap_or(""),
                    l["file_count"]
                );
                if show_sep {
                    let _ = write!(out, "  {}", describe_origins(&l["separators"]));
                }
                out.push('\n');
            }
        }
    }
    if rows.is_empty() {
        out.push_str("(no child prefixes)\n");
    }
    if count {
        let _ = writeln!(
            out,
            "{} valid files; {} exact-base files; {} invalid files",
            report["counts"]["valid_files"],
            report["counts"]["base_files"],
            report["counts"]["invalid_files"]
        );
    }
    if report["coverage"]["overlapping_rows"] == true {
        out.push_str(
            "Multiple separator interpretations overlap; row shares can sum above 100%.\n",
        );
    }
    // A fresh filesystem example cannot reconstruct a transient stdin selection.
    if report["coverage"]["input"] == "filesystem" {
        let mut common: Vec<_> = rows.iter().collect();
        common.sort_by(|a, b| {
            b["file_count"]
                .as_u64()
                .cmp(&a["file_count"].as_u64())
                .then_with(|| a["segments"].to_string().cmp(&b["segments"].to_string()))
        });
        let quote = |s: &str| {
            let escaped = if cfg!(windows) {
                s.replace('\'', "''")
            } else {
                s.replace('\'', "'\\''")
            };
            format!("'{escaped}'")
        };
        for row in common.into_iter().take(3) {
            let segments: Vec<_> = row["segments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap())
                .collect();
            let root = report["root"].as_str().unwrap();
            if root.chars().any(char::is_control)
                || segments.iter().any(|s| s.chars().any(char::is_control))
            {
                continue;
            }
            let query_sep = report["query_separator"]
                .as_str()
                .unwrap_or(".")
                .chars()
                .next()
                .unwrap();
            let override_sep = if segments.iter().any(|s| s.contains(query_sep)) {
                row["separators"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|o| o["separator"].as_str()?.chars().next())
                    .find(|sep| !segments.iter().any(|s| s.contains(*sep)))
            } else {
                None
            };
            if segments.iter().any(|s| s.contains(query_sep)) && override_sep.is_none() {
                continue;
            }
            let argument = quote(&segments.join(&override_sep.unwrap_or(query_sep).to_string()));
            let mut extra = override_sep
                .map(|sep| format!(" --sep {}", quote(&sep.to_string())))
                .unwrap_or_default();
            if let Some(marker) = report.get("marker").and_then(Value::as_str) {
                if marker.chars().any(char::is_control) {
                    continue;
                }
                if let Some(separators) = report["explicit_separators"].as_array() {
                    for sep in separators.iter().filter_map(Value::as_str) {
                        if !sep.chars().any(char::is_control)
                            && override_sep.map(|c| c.to_string()).as_deref() != Some(sep)
                        {
                            extra.push_str(&format!(" --sep {}", quote(sep)));
                        }
                    }
                }
                if let Some(depth) = report["max_depth"].as_u64() {
                    extra.push_str(&format!(" --depth {depth}"));
                }
                extra.push_str(&format!(" --marker {}", quote(marker)));
            }
            let _ = writeln!(
                out,
                "Full hierarchy: recur tree {argument} -d {}{extra}",
                quote(root)
            );
            let _ = writeln!(
                out,
                "Next prefixes:  recur tree {argument} --pre -d {}{extra}",
                quote(root)
            );
        }
    }
    for d in report["diagnostics"].as_array().unwrap() {
        let _ = writeln!(out, "Incomplete classification: {d}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_walk_errors_and_human_rendering_remain_visible() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("main.command.complete.md"), "fixture").unwrap();
        let mut diagnostics = Vec::new();
        let entries = walkdir::WalkDir::new(temp.path().join("absent"))
            .into_iter()
            .chain(walkdir::WalkDir::new(temp.path()));
        let paths = walk_candidates(entries, &mut diagnostics);
        assert_eq!(paths.len(), 1);
        assert_eq!(diagnostics[0]["code"], "walk_error");
        let report = collect(
            &PrefixOptions {
                root: temp.path().into(),
                base: None,
                separators: vec![],
                display_separator: None,
                max_depth: None,
                show_dirs: true,
            },
            None,
        )
        .unwrap();
        let text = render(&report, true, true, false);
        assert!(text.contains("\\- \"main\""));
        assert!(text.contains("100.0%"));
        assert!(text.contains("sep=\".\" default"));
        assert!(!text.contains("main.command.complete.md"));
        assert!(text.contains("Full hierarchy: recur tree 'main'"));
        assert!(render(&report, false, false, true).contains("└─ \"main\""));
    }

    #[test]
    fn examples_rank_occurrences_preserve_root_and_omit_stdin_suggestions() {
        let temp = tempfile::tempdir().unwrap();
        let paths: Vec<_> = ["alpha.md", "omega.one.md", "omega.two.md"]
            .iter()
            .map(|name| {
                let p = temp.path().join(name);
                std::fs::write(&p, "fixture").unwrap();
                p
            })
            .collect();
        let options = PrefixOptions {
            root: temp.path().into(),
            base: None,
            separators: vec![],
            display_separator: None,
            max_depth: None,
            show_dirs: false,
        };
        let report = collect(&options, None).unwrap();
        let text = render(&report, false, false, false);
        assert!(
            text.find("Full hierarchy: recur tree 'omega'").unwrap()
                < text.find("Full hierarchy: recur tree 'alpha'").unwrap()
        );
        assert!(text.contains(&format!(
            "-d '{}'",
            report["root"].as_str().unwrap().replace('\'', "''")
        )));
        assert_eq!(report["prefixes"].as_array().unwrap().len(), 2);
        let selected = collect(&options, Some(paths)).unwrap();
        assert!(!render(&selected, true, true, false).contains("Full hierarchy:"));
    }
}
