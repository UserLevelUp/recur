//! Inventory recorded lifecycle markers using directory entries only.
//! consumer: main.command.status.orientation
use anyhow::{ensure, Context, Result};
use recur::{project_config, warp_discovery, warp_policy::WarpPolicy};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(clap::Args, Default)]
pub struct Args {
    #[arg(skip)]
    pub separator: Option<char>,
    /// List records under this whole-segment subject prefix
    subject: Option<String>,
    /// Restrict a subject drill-down to its exact summary group
    #[arg(long, requires = "subject")]
    exact_group: bool,
    /// Select this exact recorded marker
    #[arg(long)]
    marker: Option<String>,
    /// Project or directory to inspect (defaults to the working directory)
    #[arg(short = 'd', long)]
    dir: Option<PathBuf>,
    /// Display every observed row
    #[arg(long)]
    all: bool,
    /// Maximum directory entries to inspect (default 50000)
    #[arg(long)]
    max_entries: Option<usize>,
}

struct Rule {
    marker: String,
    class: &'static str,
    source: String,
    priority: u8,
}

struct Scope {
    boundary: PathBuf,
    root: PathBuf,
    designated: bool,
    sep: char,
    rules: Vec<Rule>,
    exclude: Vec<String>,
    unavailable: bool,
}

fn relative(path: &Path, root: &Path) -> String {
    let rel = path
        .strip_prefix(root)
        .expect("path inside selected boundary");
    if rel.as_os_str().is_empty() {
        ".".into()
    } else {
        rel.to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/")
    }
}

fn status_field<'a>(section: Option<&'a toml::Value>, key: &str) -> Result<Option<&'a str>> {
    section
        .and_then(|s| s.get(key))
        .map(|v| {
            v.as_str()
                .with_context(|| format!("status.{key} must be a string"))
        })
        .transpose()
}

impl Scope {
    fn resolve(selected: &Path, explicit_sep: Option<char>) -> Result<Self> {
        let boundary = selected
            .canonicalize()
            .with_context(|| format!("cannot open {}", selected.display()))?;
        ensure!(boundary.is_dir(), "status scope must be a directory");
        let cfg = project_config::load_nearest(&boundary)?;
        let config: Option<toml::Value> = cfg
            .as_ref()
            .map(|c| -> Result<_> { Ok(toml::from_str(&fs::read_to_string(&c.config_path)?)?) })
            .transpose()?;
        let status = config.as_ref().and_then(|c| c.get("status"));
        ensure!(
            status.is_none_or(|s| s.is_table()),
            "status must be a table"
        );
        let mut root = boundary.clone();
        let mut designated = false;
        let configured = status_field(status, "dir")?;
        if let Some(dir) = configured {
            let dir = Path::new(dir);
            ensure!(
                !dir.as_os_str().is_empty()
                    && dir
                        .components()
                        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
                "status.dir must be a contained relative directory"
            );
            let lane = cfg.as_ref().unwrap().project_root.join(dir);
            if lane.starts_with(&boundary) {
                root = lane;
                designated = true;
            } else if boundary.starts_with(&lane) {
                designated = true;
            }
        } else if boundary.file_name().is_some_and(|n| n == "status") {
            designated = true;
        } else {
            let lane = boundary.join("status");
            match fs::symlink_metadata(&lane) {
                Ok(m) if m.is_dir() && !m.file_type().is_symlink() => {
                    root = lane;
                    designated = true;
                }
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        // A configured route through a symlink or a missing directory is unavailable.
        let unavailable = root.ancestors().take_while(|p| *p != boundary).any(|p| {
            !fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
        });
        let status_sep = status_field(status, "sep")?
            .map(|s| -> Result<char> {
                let mut chars = s.chars();
                let sep = chars.next().context("empty status.sep")?;
                ensure!(
                    chars.next().is_none() && !matches!(sep, '/' | '\\'),
                    "status.sep must be a single filename separator"
                );
                Ok(sep)
            })
            .transpose()?;
        let lane_sep = cfg.as_ref().and_then(|c| c.separator_for_dir(&root));
        let configured_sep = if designated || configured.is_none() {
            status_sep.or(lane_sep)
        } else {
            lane_sep
        };
        let sep = explicit_sep.or(configured_sep).unwrap_or('.');
        let mut rules = Vec::new();
        for (class, field) in [
            ("current", "current_suffix"),
            ("todo", "todo_suffix"),
            ("complete", "complete_suffix"),
        ] {
            if let Some(s) = status_field(status, field)? {
                let marker = s.strip_suffix(".md").unwrap_or(s);
                let marker = marker
                    .strip_prefix(sep)
                    .or_else(|| marker.strip_prefix('.'))
                    .unwrap_or(marker);
                ensure!(
                    !marker.is_empty()
                        && !marker.contains(['/', '\\'])
                        && marker.split(sep).all(|s| !s.is_empty()),
                    "invalid status.{field}"
                );
                rules.push(Rule {
                    marker: marker.into(),
                    class,
                    source: format!("status.{field}"),
                    priority: 0,
                });
            } else {
                rules.push(Rule {
                    marker: class.into(),
                    class,
                    source: "defaults".into(),
                    priority: 2,
                });
            }
        }
        let warp = WarpPolicy::load_groups(&boundary)?;
        for (group, suffixes) in [
            ("active", warp.active),
            ("complete", warp.complete),
            ("interesting", warp.interesting),
            ("blocked", warp.blocked),
        ] {
            // Only configured groups extend the status vocabulary.
            if warp.field_sources[group] == "defaults" {
                continue;
            }
            for suffix in suffixes {
                rules.push(Rule {
                    marker: suffix.replace('.', &sep.to_string()),
                    class: group,
                    source: format!("warp.suffixes.{group}"),
                    priority: 1,
                });
            }
        }
        let exclude = warp_discovery::load_recursive_exclusions(&boundary)?;
        Ok(Self {
            boundary,
            root,
            designated,
            sep,
            rules,
            exclude,
            unavailable,
        })
    }

    fn record(&self, path: &Path) -> Option<Record> {
        let stem = path.file_name()?.to_str()?.strip_suffix(".md")?;
        let (name, ending) = stem.rsplit_once(self.sep)?;
        if stem.split(self.sep).any(str::is_empty) {
            return None;
        }
        let mut matches: Vec<_> = self
            .rules
            .iter()
            .filter(|r| {
                stem.strip_suffix(&r.marker)
                    .is_some_and(|s| s.ends_with(self.sep))
            })
            .collect();
        matches.sort_by_key(|r| (r.priority, std::cmp::Reverse(r.marker.len())));
        let (name, marker, class, source) = if let Some(rule) = matches.first() {
            let tied: Vec<_> = matches
                .iter()
                .take_while(|r| r.priority == rule.priority && r.marker == rule.marker)
                .collect();
            let ambiguous = tied.iter().any(|r| r.class != rule.class);
            (
                stem.strip_suffix(&rule.marker)?.strip_suffix(self.sep)?,
                rule.marker.as_str(),
                if ambiguous { "ambiguous" } else { rule.class },
                tied.iter()
                    .map(|r| r.source.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            )
        } else if self.designated {
            (name, ending, "observed", "observed_ending".into())
        } else {
            return None;
        };
        let segments = name.split(self.sep).map(str::to_owned).collect();
        Some(Record {
            segments,
            path: relative(path, &self.boundary),
            marker: marker.into(),
            class,
            source,
        })
    }
}

struct Record {
    segments: Vec<String>,
    path: String,
    marker: String,
    class: &'static str,
    source: String,
}
impl Record {
    fn attention(&self) -> bool {
        matches!(self.class, "active" | "current" | "todo" | "blocked")
    }
}

#[derive(Default, Serialize)]
struct Coverage {
    complete: bool,
    entries_visited: usize,
    max_entries: usize,
    artifact_body_reads: usize,
}
#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct Diagnostic {
    code: &'static str,
    path: String,
}

// consumer: main.command.status.orientation.inventory
fn scan(scope: &Scope, limit: usize) -> (Vec<Record>, Coverage, BTreeSet<Diagnostic>) {
    let mut coverage = Coverage {
        complete: true,
        max_entries: limit,
        ..Default::default()
    };
    let mut diagnostics = BTreeSet::new();
    let mut records = Vec::new();
    let mut todo = vec![scope.root.clone()];
    while let Some(dir) = todo.pop() {
        let mut incomplete = |code| {
            coverage.complete = false;
            diagnostics.insert(Diagnostic {
                code,
                path: relative(&dir, &scope.boundary),
            });
        };
        if scope.unavailable {
            incomplete("status_lane_unavailable");
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            incomplete("unreadable_directory");
            continue;
        };
        let mut siblings = Vec::new();
        let mut capped = false;
        for entry in entries {
            if coverage.entries_visited == limit {
                incomplete("entry_budget");
                capped = true;
                break;
            }
            coverage.entries_visited += 1;
            match entry.and_then(|e| Ok((e.file_name(), e.file_type()?))) {
                Ok(pair) => siblings.push(pair),
                Err(_) => incomplete("unreadable_entry"),
            }
        }
        if capped {
            break;
        }
        siblings.sort_by(|a, b| a.0.cmp(&b.0));
        let mut dirs = Vec::new();
        for (name, kind) in siblings {
            let path = dir.join(&name);
            let name = name.to_string_lossy();
            if kind.is_dir()
                && !name.starts_with('.')
                && !scope.exclude.iter().any(|n| n.eq_ignore_ascii_case(&name))
            {
                dirs.push(path);
            } else if kind.is_file() {
                if let Some(r) = scope.record(&path) {
                    records.push(r);
                }
            }
        }
        todo.extend(dirs.into_iter().rev());
    }
    (records, coverage, diagnostics)
}

fn next_argv(args: &Args, subject: &str, exact: bool) -> Vec<String> {
    let mut argv = vec!["recur".into(), "status".into(), subject.into()];
    if exact {
        argv.push("--exact-group".into());
    }
    if let Some(marker) = &args.marker {
        argv.extend(["--marker".into(), marker.clone()]);
    }
    if let Some(dir) = &args.dir {
        argv.extend(["-d".into(), dir.to_string_lossy().into_owned()]);
    }
    if let Some(n) = args.max_entries {
        argv.extend(["--max-entries".into(), n.to_string()]);
    }
    if let Some(sep) = args.separator {
        argv.extend(["--sep".into(), sep.to_string()]);
    }
    if args.all {
        argv.push("--all".into());
    }
    argv
}

fn overview(args: &Args) -> Result<Value> {
    let selected = args.dir.as_deref().unwrap_or(Path::new("."));
    let scope = Scope::resolve(selected, args.separator)?;
    let prefix: Vec<_> = args
        .subject
        .iter()
        .flat_map(|s| s.split(scope.sep).map(str::to_owned))
        .collect();
    ensure!(
        prefix.iter().all(|s| !s.is_empty()),
        "subject contains an empty segment"
    );
    ensure!(
        args.marker.as_ref().is_none_or(|m| !m.is_empty()),
        "marker cannot be empty"
    );
    let (mut records, coverage, mut diagnostics) = scan(&scope, args.max_entries.unwrap_or(50_000));
    records.retain(|r| {
        r.segments.starts_with(&prefix)
            && (!args.exact_group || prefix.len() == r.segments.len().min(2))
            && args.marker.as_ref().is_none_or(|m| *m == r.marker)
    });
    records.sort_by(|a, b| {
        b.attention()
            .cmp(&a.attention())
            .then_with(|| a.path.cmp(&b.path))
    });
    for r in records.iter().filter(|r| r.class == "ambiguous") {
        diagnostics.insert(Diagnostic {
            code: "ambiguous_marker",
            path: r.path.clone(),
        });
    }
    let record_count = records.len();
    let mut rows = Vec::new();
    let limit = if args.all { usize::MAX } else { 6 };
    let total;
    if args.subject.is_some() {
        total = record_count;
        for r in records.into_iter().take(limit) {
            rows.push(json!({
                "path": r.path, "marker": r.marker, "classification": r.class,
                "source": r.source, "evidence_kind": "recorded_marker"
            }));
        }
    } else {
        let mut groups = BTreeMap::new();
        for r in &records {
            groups
                .entry(&r.segments[..2.min(r.segments.len())])
                .or_insert_with(Vec::new)
                .push(r);
        }
        let parents: BTreeSet<_> = groups
            .keys()
            .filter(|key| key.len() == 2)
            .map(|key| key[0].clone())
            .collect();
        let mut groups: Vec<_> = groups
            .into_iter()
            .map(|(key, rs)| (key, rs.iter().filter(|r| r.attention()).count(), rs))
            .collect();
        groups.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| b.2.len().cmp(&a.2.len()))
                .then_with(|| a.0.cmp(b.0))
        });
        total = groups.len();
        for (segments, attention, rs) in groups.into_iter().take(limit) {
            let subject = segments.join(&scope.sep.to_string());
            let mut counts = BTreeMap::new();
            for r in &rs {
                *counts
                    .entry((&r.marker, r.class, &r.source))
                    .or_insert(0usize) += 1;
            }
            let markers: Vec<_> = counts.into_iter().map(|((marker, class, source), count)| {
                json!({"marker": marker, "classification": class, "source": source, "count": count})
            }).collect();
            let exact = segments.len() == 1 && parents.contains(&segments[0]);
            rows.push(json!({
                "subject": subject, "subject_segments": segments, "record_count": rs.len(),
                "attention_count": attention, "markers": markers, "sample_path": rs[0].path,
                "evidence_kind": "recorded_marker", "next_argv": next_argv(args, &subject, exact)
            }));
        }
    }
    Ok(json!({
        "schema": "recur-status-overview-v1",
        "scope": {
            "directory": selected.to_string_lossy(), "effective_root": relative(&scope.root, &scope.boundary),
            "designated_status_lane": scope.designated, "excluded_directories": scope.exclude,
            "skip_hidden_directories": true, "separator": scope.sep, "subject": args.subject,
            "marker": args.marker, "exact_group": args.exact_group
        },
        "view": if args.subject.is_some() {"paths"} else {"subjects"},
        "units": "distinct regular record paths with filename markers", "record_count": record_count,
        "presentation": {"total": total, "shown": rows.len(), "omitted": total - rows.len()},
        "rows": rows, "coverage": coverage, "diagnostics": diagnostics
    }))
}

pub fn execute(args: Args, json_output: bool) -> Result<()> {
    let data = overview(&args)?;
    if json_output {
        println!("{}", serde_json::to_string_pretty(&data)?);
        return Ok(());
    }
    let scope = &data["scope"];
    println!(
        "Recorded status in {} (under {})",
        scope["effective_root"].as_str().unwrap(),
        scope["directory"].as_str().unwrap()
    );
    let partial = data["coverage"]["complete"] == false;
    println!(
        "{}{} distinct record paths counted by filename marker",
        if partial { "At least " } else { "" },
        data["record_count"]
    );
    for row in data["rows"].as_array().unwrap() {
        if let Some(path) = row["path"].as_str() {
            println!(
                "  {}  {} ({}; {})",
                path,
                row["marker"].as_str().unwrap(),
                row["classification"].as_str().unwrap(),
                row["source"].as_str().unwrap()
            );
        } else {
            let markers: Vec<_> = row["markers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| {
                    format!(
                        "{} {} [{} from {}]",
                        m["count"],
                        m["marker"].as_str().unwrap(),
                        m["classification"].as_str().unwrap(),
                        m["source"].as_str().unwrap()
                    )
                })
                .collect();
            let cmd: Vec<_> = row["next_argv"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    let s = v.as_str().unwrap();
                    if s.chars()
                        .all(|c| c.is_alphanumeric() || "-_./:\\".contains(c))
                    {
                        s.into()
                    } else {
                        format!("'{}'", s.replace('\'', "''"))
                    }
                })
                .collect();
            println!(
                "  {}  {} ({})  {}  -> {}",
                row["subject"].as_str().unwrap(),
                row["record_count"],
                markers.join(", "),
                row["sample_path"].as_str().unwrap(),
                cmd.join(" ")
            );
        }
    }
    let omitted = data["presentation"]["omitted"].as_u64().unwrap();
    if omitted > 0 {
        println!("{omitted} more observed rows. Use --all.");
    }
    if partial {
        println!("Partial coverage. The number of unvisited records is unknown.");
    }
    let diagnostics = data["diagnostics"].as_array().unwrap();
    for d in diagnostics.iter().take(3) {
        println!(
            "  {} at {}",
            d["code"].as_str().unwrap(),
            d["path"].as_str().unwrap()
        );
    }
    if diagnostics.len() > 3 {
        println!("{} more diagnostics. Use --json.", diagnostics.len() - 3);
    }
    println!("For recorded watcher state use recur watch.");
    Ok(())
}

#[cfg(test)]
#[path = "main_command_status_tests.rs"]
mod tests;
