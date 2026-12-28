//! Implementation of the watch command.
//!
//! This module maps to hierarchical name: main.command.watch.impl

use anyhow::Context;
use notify::{recommended_watcher, Event, EventKind, RecursiveMode, Watcher};
use recur::parser::{HierarchicalName, HierarchyPattern};
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

const WATCH_STATE_DIR: &str = ".recur/watch";
const STATUS_PREFIX: &str = "recur-watch.";
const STATUS_SUFFIX: &str = ".status.current.md";
const STAGING_SUFFIX: &str = ".status.current.md.tmp";

enum WatchFormat {
    Oneline,
    Json,
}

struct WatchConfig {
    filter: HierarchyPattern,
    filter_raw: String,
    dir: PathBuf,
    format: WatchFormat,
    format_raw: String,
    poll_framing: Option<u64>,
    poll_framing_raw: Option<String>,
    mode: &'static str,
    state_writer: Option<WatchStateWriter>,
    runtime: RefCell<WatchRuntime>,
}

#[derive(Default)]
struct WatchRuntime {
    events_seen: u64,
    filtered_out: u64,
    last_event_at: Option<String>,
}

#[derive(Clone)]
struct WatchStateWriter {
    id: String,
    root: PathBuf,
    started_at: String,
}

#[derive(Serialize)]
struct WatchEventRecord<'a> {
    path: String,
    event_type: &'a str,
}

pub fn execute(
    watch_id: Option<String>,
    filter: String,
    dir: PathBuf,
    format: String,
    poll_framing: Option<String>,
    separator: char,
) -> anyhow::Result<()> {
    validate_dir(&dir)?;
    let state_writer = watch_id
        .map(|id| WatchStateWriter::new(id, &dir))
        .transpose()?;
    let result = execute_inner(
        filter.clone(),
        dir.clone(),
        format.clone(),
        poll_framing.clone(),
        separator,
        state_writer.clone(),
    );

    if let Err(error) = &result {
        if let Some(writer) = state_writer {
            let request = WatchStateRequest {
                filter: &filter,
                dir: &dir,
                format: &format,
                poll_framing: poll_framing.as_deref(),
                mode: mode_for_poll_framing(poll_framing.as_deref()),
            };
            let _ = writer.write_rejected(&request, &error.to_string());
        }
    }

    result
}

fn execute_inner(
    filter: String,
    dir: PathBuf,
    format: String,
    poll_framing: Option<String>,
    separator: char,
    state_writer: Option<WatchStateWriter>,
) -> anyhow::Result<()> {
    let parsed_filter = HierarchyPattern::parse_with_separator(&filter, separator)
        .with_context(|| "failed to parse watch filter pattern")?;
    let format = parse_format(&format)?;
    let poll_framing_raw = poll_framing.clone();
    let poll_framing = parse_poll_framing(poll_framing)?;
    let mode = if poll_framing.is_some() {
        "poll"
    } else {
        "stream"
    };
    let config = WatchConfig {
        filter: parsed_filter,
        filter_raw: filter,
        dir,
        format_raw: format_to_text(&format).to_string(),
        format,
        poll_framing,
        poll_framing_raw,
        mode,
        state_writer,
        runtime: RefCell::new(WatchRuntime::default()),
    };

    write_active_state(&config)?;

    if let Some(seconds) = config.poll_framing {
        run_poll_loop(&config, seconds)
    } else {
        run_stream_loop(&config)
    }
}

fn format_to_text(format: &WatchFormat) -> &'static str {
    match format {
        WatchFormat::Oneline => "oneline",
        WatchFormat::Json => "json",
    }
}

fn parse_format(raw: &str) -> anyhow::Result<WatchFormat> {
    match raw {
        "oneline" => Ok(WatchFormat::Oneline),
        "json" => Ok(WatchFormat::Json),
        _ => anyhow::bail!("invalid --format '{}': expected 'oneline' or 'json'", raw),
    }
}

fn parse_poll_framing(raw: Option<String>) -> anyhow::Result<Option<u64>> {
    match raw {
        Some(raw) => {
            let seconds = raw.parse::<i64>().map_err(|_| {
                anyhow::anyhow!(
                    "invalid --poll-framing value '{}': expected positive integer seconds",
                    raw
                )
            })?;

            if seconds <= 0 {
                anyhow::bail!(
                    "invalid --poll-framing value '{}': expected positive integer seconds",
                    raw
                );
            }

            Ok(Some(seconds as u64))
        }
        None => Ok(None),
    }
}

fn validate_dir(dir: &Path) -> anyhow::Result<()> {
    if !dir.exists() {
        anyhow::bail!("invalid --dir '{}': directory not found", dir.display());
    }

    if !dir.is_dir() {
        anyhow::bail!("invalid --dir '{}': path is not a directory", dir.display());
    }

    Ok(())
}

fn run_stream_loop(config: &WatchConfig) -> anyhow::Result<()> {
    let (tx, rx) = channel();
    let mut watcher = recommended_watcher(move |result| {
        let _ = tx.send(result);
    })?;

    watcher.watch(&config.dir, RecursiveMode::Recursive)?;
    eprintln!(
        "recur watch: ready (stream mode, dir={})",
        config.dir.display()
    );

    loop {
        match rx.recv() {
            Ok(Ok(event)) => {
                emit_notify_event(config, event)?;
            }
            Ok(Err(_)) => {}
            Err(_) => break,
        }
    }

    Ok(())
}

fn run_poll_loop(config: &WatchConfig, seconds: u64) -> anyhow::Result<()> {
    let mut previous = collect_matching_mtimes(config)?;
    let interval = Duration::from_secs(seconds);
    eprintln!(
        "recur watch: ready (poll mode, interval={}s, dir={})",
        seconds,
        config.dir.display()
    );

    loop {
        thread::sleep(interval);

        let current = collect_matching_mtimes(config)?;

        for (path, modified) in &current {
            match previous.get(path) {
                None => emit_event(config, path, "created")?,
                Some(previous_modified) if modified > previous_modified => {
                    emit_event(config, path, "modified")?
                }
                _ => {}
            }
        }

        for path in previous.keys() {
            if !current.contains_key(path) {
                emit_event(config, path, "deleted")?;
            }
        }

        previous = current;
    }
}

// A named subscription rewrites its status even on a filtered event.
// Exclude these writes before filtering so neither one watcher nor a pair
// in the same or nested domains can trigger an endless update cycle.
fn is_watch_feedback(config: &WatchConfig, path: &Path) -> bool {
    if config.state_writer.is_none() {
        return false;
    }
    // Creating or renaming the staged file can also modify its parent.
    if path.ends_with(WATCH_STATE_DIR) {
        return true;
    }
    path.parent()
        .is_some_and(|dir| dir.ends_with(WATCH_STATE_DIR))
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.starts_with(STATUS_PREFIX)
                    && (name.ends_with(STATUS_SUFFIX) || name.ends_with(STAGING_SUFFIX))
            })
}

fn emit_notify_event(config: &WatchConfig, event: Event) -> anyhow::Result<()> {
    let Some(event_type) = classify_event_kind(&event.kind) else {
        return Ok(());
    };

    for path in event.paths {
        if is_watch_feedback(config, &path) {
            continue;
        }
        if matches_filter(&path, &config.filter) {
            emit_event(config, &path, event_type)?;
        } else {
            record_filtered(config)?;
        }
    }

    Ok(())
}

fn collect_matching_mtimes(config: &WatchConfig) -> anyhow::Result<HashMap<PathBuf, SystemTime>> {
    let mut mtimes = HashMap::new();

    for entry in WalkDir::new(&config.dir).into_iter() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path().to_path_buf();
        if is_watch_feedback(config, &path) {
            continue;
        }
        if !matches_filter(&path, &config.filter) {
            continue;
        }

        let modified = fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .with_context(|| format!("failed to read modified time for '{}'", path.display()))?;

        mtimes.insert(path, modified);
    }

    Ok(mtimes)
}

fn matches_filter(path: &Path, filter: &HierarchyPattern) -> bool {
    let Some(filename) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };

    let hierarchical_name = HierarchicalName::with_separator(filename, filter.separator);
    filter.matches(&hierarchical_name)
}

fn classify_event_kind(kind: &EventKind) -> Option<&'static str> {
    match kind {
        EventKind::Create(_) => Some("created"),
        EventKind::Modify(_) => Some("modified"),
        EventKind::Remove(_) => Some("deleted"),
        _ => None,
    }
}

fn emit_event(config: &WatchConfig, path: &Path, event_type: &'static str) -> anyhow::Result<()> {
    let path_text = path.to_string_lossy().to_string();
    // Persist the accepted event before publishing it. Consumers commonly use
    // the stdout event as the signal that the query-side status receipt is
    // ready, so publishing first creates a race where `recur watch status`
    // can still observe the initial record with no ACK.
    record_event_seen(config)?;

    let stdout = io::stdout();
    let mut handle = stdout.lock();

    match config.format {
        WatchFormat::Oneline => {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            writeln!(handle, "{} {}\t{}", timestamp, event_type, path_text)?;
        }
        WatchFormat::Json => {
            let record = WatchEventRecord {
                path: path_text,
                event_type,
            };
            writeln!(handle, "{}", serde_json::to_string(&record)?)?;
        }
    }

    handle.flush()?;
    Ok(())
}

fn record_event_seen(config: &WatchConfig) -> anyhow::Result<()> {
    {
        let mut runtime = config.runtime.borrow_mut();
        runtime.events_seen += 1;
        runtime.last_event_at = Some(now_stamp());
    }

    write_active_state(config)
}

fn record_filtered(config: &WatchConfig) -> anyhow::Result<()> {
    {
        let mut runtime = config.runtime.borrow_mut();
        runtime.filtered_out += 1;
    }

    write_active_state(config)
}

fn write_active_state(config: &WatchConfig) -> anyhow::Result<()> {
    let Some(writer) = &config.state_writer else {
        return Ok(());
    };

    let runtime = config.runtime.borrow();
    let request = WatchStateRequest {
        filter: &config.filter_raw,
        dir: &config.dir,
        format: &config.format_raw,
        poll_framing: config.poll_framing_raw.as_deref(),
        mode: config.mode,
    };

    writer.write_active(&request, &runtime)
}

struct WatchStateRequest<'a> {
    filter: &'a str,
    dir: &'a Path,
    format: &'a str,
    poll_framing: Option<&'a str>,
    mode: &'a str,
}

impl WatchStateWriter {
    fn new(id: String, dir: &Path) -> anyhow::Result<Self> {
        anyhow::ensure!(
            !id.trim().is_empty() && !id.chars().any(char::is_control),
            "watch id must be nonempty and contain no control characters"
        );
        Ok(Self {
            id: sanitize_watch_id(&id),
            root: recur::watch_eventness::status_root(dir)?,
            started_at: now_stamp(),
        })
    }

    fn write_active(
        &self,
        request: &WatchStateRequest<'_>,
        runtime: &WatchRuntime,
    ) -> anyhow::Result<()> {
        self.write_state("active", "accepted", "", request, runtime)
    }

    fn write_rejected(&self, request: &WatchStateRequest<'_>, reason: &str) -> anyhow::Result<()> {
        self.write_state(
            "stopped",
            "rejected",
            reason,
            request,
            &WatchRuntime::default(),
        )
    }

    fn write_state(
        &self,
        state: &str,
        ack: &str,
        nak_reason: &str,
        request: &WatchStateRequest<'_>,
        runtime: &WatchRuntime,
    ) -> anyhow::Result<()> {
        let poll_framing = request.poll_framing.unwrap_or("");
        let last_event_at = runtime.last_event_at.as_deref().unwrap_or("");
        let body = format!(
            "id = \"{}\"\nstate = \"{}\"\nack = \"{}\"\nnak_reason = \"{}\"\nfilter = \"{}\"\ndir = \"{}\"\nmode = \"{}\"\npoll_framing = \"{}\"\nformat = \"{}\"\npid = \"{}\"\nstarted_at = \"{}\"\nlast_event_at = \"{}\"\nevents_seen = \"{}\"\nfiltered_out = \"{}\"\n",
            escape_value(&self.id),
            escape_value(state),
            escape_value(ack),
            escape_value(nak_reason),
            escape_value(request.filter),
            escape_value(&request.dir.display().to_string()),
            escape_value(request.mode),
            escape_value(poll_framing),
            escape_value(request.format),
            std::process::id(),
            escape_value(&self.started_at),
            escape_value(last_event_at),
            runtime.events_seen,
            runtime.filtered_out,
        );

        publish_status(&self.root, &self.id, &body)
    }
}

pub(super) fn status_path(root: &Path, id: &str) -> anyhow::Result<PathBuf> {
    let dir = recur::watch_eventness::status_directory(root, true)?;
    let id = sanitize_watch_id(id);
    let path = dir.join(format!("{STATUS_PREFIX}{id}{STATUS_SUFFIX}"));
    match fs::symlink_metadata(&path) {
        Ok(meta) => anyhow::ensure!(meta.is_file(), "watch status must be a regular file"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    Ok(path)
}

// Recheck the directory for every update. Replacing the directory entry also
// protects unrelated files that share a hard link with an existing status.
pub(super) fn publish_status(root: &Path, id: &str, body: &str) -> anyhow::Result<()> {
    let path = status_path(root, id)?;
    let mut file = tempfile::Builder::new()
        .prefix(STATUS_PREFIX)
        .suffix(STAGING_SUFFIX)
        .tempfile_in(path.parent().context("missing watch status directory")?)?;
    file.write_all(body.as_bytes())?;
    file.persist(&path)
        .with_context(|| format!("failed to publish '{}'", path.display()))?;
    Ok(())
}

fn sanitize_watch_id(id: &str) -> String {
    id.chars()
        .map(|ch| match ch {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            _ => ch,
        })
        .collect()
}

fn escape_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n")
}

fn now_stamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("unix:{seconds}")
}

fn mode_for_poll_framing(poll_framing: Option<&str>) -> &'static str {
    if poll_framing.is_some() {
        "poll"
    } else {
        "stream"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_publishing_does_not_truncate_hard_links() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("project");
        fs::create_dir(&root)?;
        let target = dir.path().join("unrelated.txt");
        fs::write(&target, "untouched")?;
        let path = status_path(&root, "test")?;
        fs::hard_link(&target, &path)?;
        publish_status(&root, "test", "new status")?;
        assert_eq!(fs::read_to_string(target)?, "untouched");
        assert_eq!(fs::read_to_string(path)?, "new status");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn status_publishing_rejects_linked_files() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = status_path(dir.path(), "test")?;
        let target = dir.path().join("unrelated.txt");
        std::os::unix::fs::symlink(&target, &path)?;
        assert!(publish_status(dir.path(), "test", "new status").is_err());
        assert!(!target.exists());
        assert_eq!(fs::read_link(path)?, target);
        Ok(())
    }

    #[test]
    fn missing_watch_root_is_not_created() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let missing = dir.path().join("absent/watch");
        let result = execute(
            Some("test".into()),
            "**".into(),
            missing,
            "json".into(),
            None,
            '.',
        );
        assert!(result.is_err());
        assert!(fs::read_dir(dir.path())?.next().is_none());
        Ok(())
    }

    #[test]
    fn rejected_status_preserves_single_line_fields() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir(root.join(".recur"))?;
        assert!(WatchStateWriter::new("test\nid".into(), root).is_err());
        let result = execute(
            Some("test".into()),
            "**".into(),
            root.into(),
            "bad\r\nack = accepted".into(),
            None,
            '.',
        );
        assert!(result.is_err());
        let text =
            fs::read_to_string(root.join(".recur/watch/recur-watch.test.status.current.md"))?;
        let acks: Vec<_> = text
            .lines()
            .filter(|line| line.starts_with("ack ="))
            .collect();
        assert_eq!(acks, ["ack = \"rejected\""]);
        assert!(text.contains("bad\\r\\nack = accepted"));
        Ok(())
    }

    #[test]
    fn state_writes_do_not_feed_back_into_stream_or_poll() -> anyhow::Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path();
        fs::create_dir(dir.join(".recur"))?;
        let mut config = WatchConfig {
            filter: HierarchyPattern::parse_with_separator("task.**", '.')?,
            filter_raw: "task.**".into(),
            dir: dir.into(),
            format: WatchFormat::Json,
            format_raw: "json".into(),
            poll_framing: None,
            poll_framing_raw: None,
            mode: "stream",
            state_writer: Some(WatchStateWriter::new("own".into(), dir)?),
            runtime: RefCell::default(),
        };
        let mut event = Event::new(EventKind::Modify(notify::event::ModifyKind::Any));
        for path in [
            dir.join(".recur/watch/recur-watch.own.status.current.md"),
            dir.join(".recur/watch/recur-watch.peer.status.current.md"),
            dir.join("child/.recur/watch/recur-watch.worker.status.current.md"),
            dir.join(".recur/watch/recur-watch.staged.status.current.md.tmp"),
        ] {
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(&path, "original")?;
            event = event.add_path(path);
        }
        emit_notify_event(&config, event.add_path(dir.join(".recur/watch")))?;
        assert_eq!(config.runtime.borrow().filtered_out, 0);
        assert_eq!(config.runtime.borrow().events_seen, 0);

        // Ordinary Eventness, even with a similar name, is still watchable.
        let user_record = dir.join("recur-watch.own.status.current.md");
        fs::write(&user_record, "user record")?;
        let changed = Event::new(EventKind::Create(notify::event::CreateKind::File));
        emit_notify_event(&config, changed.add_path(user_record.clone()))?;
        assert_eq!(config.runtime.borrow().filtered_out, 1);
        let other = dir.join(".recur/watch/task.todo.md");
        fs::write(&other, "task")?;
        config.filter = HierarchyPattern::parse_with_separator("**", '.')?;
        let polled = collect_matching_mtimes(&config)?;
        assert_eq!(polled.len(), 2);
        assert!(polled.contains_key(&user_record) && polled.contains_key(&other));

        // An unnamed observer never writes status, so it can inspect all six files.
        config.state_writer = None;
        assert_eq!(collect_matching_mtimes(&config)?.len(), 6);
        Ok(())
    }
}
