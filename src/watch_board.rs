//! Local Watch board lifecycle. Each board owns an explicitly selected root.
use crate::watch_board_events as events;
use anyhow::{ensure, Context, Result};
use clap::Subcommand;
use fs2::FileExt;
use recur::{r#trait::resolve_trace_id_policy, watch_eventness as topics};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
use tempfile::NamedTempFile;

#[path = "uuid7.rs"]
mod uuid;

const MANIFEST: &str = "watch.board.manifest.json";
const LOCK: &str = "watch.board.lock";
const MAX_NODES: usize = 1024;

#[derive(Subcommand)]
pub enum Command {
    /// Create a new board in this directory, or resume its existing identity
    Create {
        label: String,
        #[arg(long, requires = "revision")]
        warp_uuid: Option<String>,
        #[arg(long, requires = "warp_uuid")]
        revision: Option<String>,
        #[arg(long)]
        confirm: bool,
    },
    /// Register a child inbox. Nodes use full dotted paths starting at root
    AddNode {
        node: String,
        #[arg(long)]
        parent: String,
        #[arg(long)]
        confirm: bool,
    },
    /// Publish an assignment from a parent to an immediate child
    Assign {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        task: String,
        #[arg(long)]
        attempt: u64,
        #[arg(long)]
        body: String,
        #[arg(long)]
        confirm: bool,
    },
    /// Return a result for an exact assignment and attempt
    Reply {
        assignment: String,
        #[arg(long)]
        attempt: u64,
        #[arg(long)]
        body: String,
        #[arg(long)]
        evidence: Vec<PathBuf>,
        #[arg(long)]
        confirm: bool,
    },
    /// Record a review decision for a result and preserve its rationale
    Review {
        result: String,
        #[arg(long)]
        decision: String,
        #[arg(long)]
        reason: String,
        #[arg(long)]
        confirm: bool,
    },
    /// Observe an inbox using this node's persistent subscription
    Drain {
        node: String,
        #[arg(long, default_value_t = 100)]
        max_events: usize,
        #[arg(long)]
        confirm: bool,
    },
    /// Recover the trace IDs from an already committed delivery
    Replay {
        node: String,
        #[arg(long)]
        sequence: u64,
    },
    /// Inspect the board, current attempts, review decisions and findings
    Show,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub parent: Option<String>,
    pub inbox: PathBuf,
    pub topic: String,
    pub producer_role: String,
    pub producer_keywords: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WarpLink {
    uuid: String,
    revision: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    schema: String,
    pub id: String,
    pub label: String,
    root: PathBuf,
    warp: Option<WarpLink>,
    pub nodes: BTreeMap<String, Node>,
}

pub(crate) fn uuid_hex() -> Result<String> {
    Ok(uuid::uuid7()?.replace('-', ""))
}

pub(crate) fn fault(point: &str) -> Result<()> {
    if cfg!(feature = "watch-test-hooks")
        && std::env::var("RECUR_WATCH_TEST_FAULT").as_deref() == Ok(point)
    {
        std::process::exit(86);
    }
    Ok(())
}

/// Check existing components, including links to nonexistent targets, before any I/O.
pub(crate) fn safe_path(root: &Path, relative: &Path) -> Result<PathBuf> {
    ensure!(!relative.as_os_str().is_empty(), "empty board path");
    let mut path = root.to_owned();
    for part in relative.components() {
        if part == Component::CurDir {
            continue;
        }
        let Component::Normal(name) = part else {
            anyhow::bail!("board path must be root-relative without traversal");
        };
        let name = name.to_str().context("board paths require UTF-8")?;
        ensure!(
            !name.contains([':', '\\']) && !name.chars().any(char::is_control),
            "invalid board path"
        );
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(meta) => ensure!(
                !meta.file_type().is_symlink() && path.canonicalize()?.starts_with(root),
                "linked or escaping board path"
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(path)
}

pub(crate) fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    const MAX: u64 = 16 * 1024 * 1024;
    ensure!(
        fs::symlink_metadata(path)?.is_file(),
        "expected a regular file"
    );
    let file = File::open(path)?;
    ensure!(file.metadata()?.len() <= MAX, "board file too large");
    let mut data = Vec::new();
    file.take(MAX + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX, "board file too large");
    Ok(data)
}

fn staged(dir: &Path, bytes: &[u8]) -> Result<NamedTempFile> {
    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

/// Stage outside the inbox so an ordinary topic drain cannot see a partial producer.
pub(crate) fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let staging = path
        .parent()
        .and_then(Path::parent)
        .context("missing event staging directory")?;
    match staged(staging, bytes)?.persist_noclobber(path) {
        Ok(_) => Ok(()),
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
            ensure!(
                read_bytes(path)? == bytes,
                "conflicting immutable publication"
            );
            Ok(())
        }
        Err(e) => Err(e.error.into()),
    }
}

fn valid_segment(name: &str) -> bool {
    let reserved = ["inbox", "con", "prn", "aux", "nul"];
    !name.is_empty()
        && name.len() <= 32
        && name.as_bytes()[0].is_ascii_lowercase()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !reserved.contains(&name)
        && !(name.len() == 4
            && (name.starts_with("com") || name.starts_with("lpt"))
            && name.as_bytes()[3].is_ascii_digit())
}

fn route(board: &str, node: &str, roles: &[String]) -> Result<Node> {
    let parts: Vec<_> = node.split('.').collect();
    ensure!(
        parts.first() == Some(&"root")
            && parts.len() <= 12
            && node.len() <= 200
            && parts.iter().all(|p| valid_segment(p)),
        "invalid board node '{node}'"
    );
    let role = roles
        .iter()
        .find(|r| r.as_str() == "publish")
        .or_else(|| roles.first())
        .context("missing producer keywords")?;
    ensure!(
        !role.trim().is_empty() && !role.contains(':') && !role.chars().any(char::is_control),
        "invalid producer role"
    );
    let mut inbox = PathBuf::from("nodes");
    inbox.extend(parts);
    inbox.push("inbox");
    Ok(Node {
        parent: node.rsplit_once('.').map(|(p, _)| p.to_owned()),
        inbox,
        topic: format!("{board}.{node}.inbox"),
        producer_role: role.clone(),
        producer_keywords: roles.to_vec(),
    })
}

fn load(root: &Path) -> Result<Board> {
    let b: Board = serde_json::from_slice(&read_bytes(&safe_path(root, Path::new(MANIFEST))?)?)?;
    let hex = b.id.strip_prefix("watch.b").context("invalid board ID")?;
    ensure!(
        b.schema == "watch-board-v1"
            && b.root == root
            && hex.len() == 32
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && &hex[12..13] == "7"
            && matches!(hex.as_bytes()[16], b'8' | b'9' | b'a' | b'b'),
        "invalid board manifest or root"
    );
    ensure!(
        b.nodes.contains_key("root") && b.nodes.len() <= MAX_NODES,
        "invalid board tree"
    );
    for (name, node) in &b.nodes {
        ensure!(
            route(&b.id, name, &node.producer_keywords)? == *node,
            "inconsistent board route"
        );
        if let Some(parent) = &node.parent {
            ensure!(b.nodes.contains_key(parent), "missing parent node");
        }
        safe_path(root, &node.inbox)?;
    }
    Ok(b)
}

fn save(root: &Path, board: &Board) -> Result<()> {
    let dest = safe_path(root, Path::new(MANIFEST))?;
    staged(root, &serde_json::to_vec_pretty(board)?)?.persist(dest)?;
    Ok(())
}

fn provision(root: &Path, name: &str, node: &Node) -> Result<()> {
    fs::create_dir_all(safe_path(root, &node.inbox)?)?;
    topics::create_with_roles(
        root,
        &node.topic,
        None,
        &format!("{}.**", node.topic),
        &node.inbox,
        true,
        node.producer_keywords.clone(),
    )?;
    topics::subscribe(root, &node.topic, name, true)?;
    Ok(())
}

fn check_inbox(root: &Path, node: &Node) -> Result<()> {
    let path = safe_path(root, &node.inbox)?;
    if path.try_exists()? {
        ensure!(path.is_dir(), "board inbox path is occupied by a file");
        topics::create_with_roles(
            root,
            &node.topic,
            None,
            &format!("{}.**", node.topic),
            &node.inbox,
            false,
            node.producer_keywords.clone(),
        )?;
    }
    Ok(())
}

fn lookup<'a>(b: &'a Board, name: &str) -> Result<&'a Node> {
    b.nodes
        .get(name)
        .with_context(|| format!("unknown board node '{name}'"))
}

fn link(uuid: Option<String>, revision: Option<String>) -> Result<Option<WarpLink>> {
    match (uuid, revision) {
        (Some(uuid), Some(revision)) => {
            ensure!(
                uuid.len() == 36
                    && uuid
                        .bytes()
                        .enumerate()
                        .all(|(i, b)| if [8, 13, 18, 23].contains(&i) {
                            b == b'-'
                        } else {
                            b.is_ascii_hexdigit()
                        })
                    && !revision.trim().is_empty()
                    && revision.len() <= 256
                    && !revision.chars().any(char::is_control),
                "invalid Warp UUID or revision"
            );
            Ok(Some(WarpLink { uuid, revision }))
        }
        (None, None) => Ok(None),
        _ => anyhow::bail!("supply both Warp UUID and revision"),
    }
}

fn create(root: &Path, label: String, warp: Option<WarpLink>, confirm: bool) -> Result<Value> {
    ensure!(
        !label.trim().is_empty() && label.len() <= 256 && !label.chars().any(char::is_control),
        "invalid board label"
    );
    let exists = safe_path(root, Path::new(MANIFEST))?.exists();
    let b = if exists {
        let b = load(root)?;
        ensure!(
            b.label == label && warp.as_ref().map_or(true, |w| Some(w) == b.warp.as_ref()),
            "conflicting board identity or Warp link"
        );
        b
    } else {
        let id = format!("watch.b{}", uuid_hex()?);
        let nodes = BTreeMap::from([(
            "root".into(),
            route(
                &id,
                "root",
                &resolve_trace_id_policy(root)?.producer_keywords,
            )?,
        )]);
        Board {
            schema: "watch-board-v1".into(),
            id,
            label,
            root: root.into(),
            warp,
            nodes,
        }
    };
    check_inbox(root, lookup(&b, "root")?)?;
    if confirm {
        if !exists {
            save(root, &b)?;
            fault("board-after-identity")?;
        }
        provision(root, "root", lookup(&b, "root")?)?;
    }
    Ok(
        json!({"id":b.id,"label":b.label,"root":root,"nodes":b.nodes,"confirmed":confirm,"warp":b.warp}),
    )
}

fn add(root: &Path, b: &mut Board, name: &str, parent: &str, confirm: bool) -> Result<Value> {
    lookup(b, parent)?;
    let key = if name.contains('.') {
        ensure!(
            name.rsplit_once('.').map(|(p, _)| p) == Some(parent),
            "conflicting parent for qualified node"
        );
        name.to_owned()
    } else {
        format!("{parent}.{name}")
    };
    let node = match b.nodes.get(&key) {
        Some(node) => node.clone(),
        None => {
            ensure!(b.nodes.len() < MAX_NODES, "board node budget exceeded");
            let mut node = route(
                &b.id,
                &key,
                &resolve_trace_id_policy(root)?.producer_keywords,
            )?;
            if let Some(roles) = topics::registered_producer_keywords(root, &node.topic)? {
                node = route(&b.id, &key, &roles)?;
            }
            node
        }
    };
    check_inbox(root, &node)?;
    if confirm {
        provision(root, &key, &node)?;
        if !b.nodes.contains_key(&key) {
            fault("board-after-node-registration")?;
            b.nodes.insert(key.clone(), node.clone());
            save(root, b)?;
        }
    }
    Ok(
        json!({"node":key,"inbox":node.inbox,"topic":node.topic,"parent":parent,"confirmed":confirm}),
    )
}

pub fn print_summary(view: &Value) -> Result<()> {
    let mut output = std::io::stdout().lock();
    let text = |v: &Value| v.as_str().unwrap_or("").to_owned();
    writeln!(output, "{}  {}", text(&view["label"]), text(&view["id"]))?;
    if let Some(nodes) = view["nodes"].as_object() {
        for (name, node) in nodes {
            writeln!(output, "  {name}  {}", text(&node["inbox"]))?;
        }
    }
    if let Some(tasks) = view["tasks"].as_array() {
        writeln!(output, "{} assignment(s)", tasks.len())?;
        for task in tasks {
            writeln!(
                output,
                "  [{}] {} -> {}  {} (attempt {})",
                text(&task["state"]),
                text(&task["from"]),
                text(&task["to"]),
                text(&task["task"]),
                task["attempt"]
            )?;
            for key in ["assignment", "result", "review", "reason"] {
                if let Some(value) = task[key].as_str() {
                    writeln!(output, "    {key}  {value}")?;
                }
            }
        }
    }
    if let Some(findings) = view["findings"].as_array() {
        for finding in findings {
            writeln!(output, "  Finding  {finding}")?;
        }
    }
    Ok(())
}

pub fn run(directory: &Path, command: Command) -> Result<Value> {
    use Command::*;
    let root = directory
        .canonicalize()
        .context("select an existing board directory with -d")?;
    ensure!(root.is_dir(), "board root must be a directory");
    let exclusive = matches!(
        &command,
        Create { confirm: true, .. }
            | AddNode { confirm: true, .. }
            | Assign { confirm: true, .. }
            | Reply { confirm: true, .. }
            | Review { confirm: true, .. }
    );
    let lock_path = safe_path(&root, Path::new(LOCK))?;
    let _lock = if exclusive {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        FileExt::lock_exclusive(&file)?;
        Some(file)
    } else if lock_path.exists() {
        let file = File::open(lock_path)?;
        FileExt::lock_shared(&file)?;
        Some(file)
    } else {
        None
    };
    if let Create {
        label,
        warp_uuid,
        revision,
        confirm,
    } = command
    {
        return create(&root, label, link(warp_uuid, revision)?, confirm);
    }
    let mut b = load(&root)?;
    match command {
        Create { .. } => unreachable!(),
        AddNode {
            node,
            parent,
            confirm,
        } => add(&root, &mut b, &node, &parent, confirm),
        Assign {
            from,
            to,
            task,
            attempt,
            body,
            confirm,
        } => events::assign(&root, &b, &from, &to, &task, attempt, &body, confirm),
        Reply {
            assignment,
            attempt,
            body,
            evidence,
            confirm,
        } => events::reply(&root, &b, &assignment, attempt, &body, &evidence, confirm),
        Review {
            result,
            decision,
            reason,
            confirm,
        } => events::review(&root, &b, &result, &decision, &reason, confirm),
        Drain {
            node,
            max_events,
            confirm,
        } => topics::drain(&root, &lookup(&b, &node)?.topic, &node, max_events, confirm),
        Replay { node, sequence } => {
            topics::replay(&root, &lookup(&b, &node)?.topic, &node, sequence)
        }
        Show => {
            let mut view = events::summary(&root, &b)?;
            view["id"] = json!(b.id);
            view["label"] = json!(b.label);
            view["warp"] = json!(b.warp);
            view["nodes"] = json!(b.nodes);
            Ok(view)
        }
    }
}
