//! Immutable local Eventness publications and review receipts for one Watch board.
//! consumer: main.command.watch.board.slice.routing
//! consumer: main.command.watch.board.slice.recovery
//! consumer: main.command.watch.board.slice.operator_view
use crate::watch_board::{fault, read_bytes, safe_path, uuid_hex, write_new, Board, Node};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

const EVENT_FIELD: &str = "board.event = ";
const REVIEW_FIELD: &str = "board.review = ";
const MAX_INBOX_BYTES: usize = 64 * 1024 * 1024;

fn hash(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Assignment,
    Result,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    board: String,
    trace_id: String,
    kind: Kind,
    from: String,
    to: String,
    task: String,
    attempt: u64,
    body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    assignment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    assignment_hash: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    evidence: BTreeMap<String, String>,
}

impl Event {
    fn file_bytes(&self, node: &Node) -> Result<Vec<u8>> {
        let paths: Vec<_> = self.evidence.keys().collect();
        Ok(format!(
            "{}: {}\nartifact.refs = {}\n{EVENT_FIELD}{}\n",
            node.producer_role,
            self.trace_id,
            serde_json::to_string(&paths)?,
            serde_json::to_string(self)?
        )
        .into_bytes())
    }

    fn filename(&self) -> String {
        format!(
            "{}.md",
            self.trace_id.rsplit('.').next().unwrap_or_default()
        )
    }

    fn validate(&self, board: &Board, recipient: &str) -> Result<()> {
        ensure!(
            self.board == board.id && self.to == recipient,
            "wrong board or recipient"
        );
        ensure!(
            destination(board, &self.trace_id)? == recipient,
            "wrong publication route"
        );
        valid_input(&self.task, self.attempt, &self.body)?;
        match self.kind {
            Kind::Assignment => {
                edge(board, &self.from, &self.to)?;
                ensure!(
                    self.assignment.is_none()
                        && self.assignment_hash.is_none()
                        && self.evidence.is_empty(),
                    "invalid assignment metadata"
                );
            }
            Kind::Result => {
                edge(board, &self.to, &self.from)?;
                let assignment = self
                    .assignment
                    .as_deref()
                    .context("missing assignment identity")?;
                ensure!(
                    destination(board, assignment)? == self.from && self.assignment_hash.is_some(),
                    "result references the wrong assignment route"
                );
            }
        }
        Ok(())
    }
}

fn valid_input(task: &str, attempt: u64, body: &str) -> Result<()> {
    ensure!(
        !task.trim().is_empty() && task.len() <= 256 && !task.chars().any(char::is_control),
        "task must be a bounded, nonempty label"
    );
    ensure!(attempt > 0, "attempt must be positive");
    ensure!(
        !body.trim().is_empty() && body.len() <= 1024 * 1024,
        "body must have 1 to 1048576 bytes"
    );
    Ok(())
}

fn edge(board: &Board, parent: &str, child: &str) -> Result<()> {
    ensure!(
        board.nodes.contains_key(parent)
            && board
                .nodes
                .get(child)
                .and_then(|node| node.parent.as_deref())
                == Some(parent),
        "assignment must route from a parent to its direct child"
    );
    Ok(())
}

fn destination<'a>(board: &Board, id: &'a str) -> Result<&'a str> {
    let route = id
        .strip_prefix(&board.id)
        .and_then(|tail| tail.strip_prefix('.'))
        .context("trace ID belongs to another board")?;
    let (node, suffix) = route
        .rsplit_once(".inbox.e")
        .context("invalid board event ID")?;
    ensure!(
        suffix.len() == 32
            && suffix
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && suffix.as_bytes()[12] == b'7'
            && matches!(suffix.as_bytes()[16], b'8' | b'9' | b'a' | b'b')
            && board.nodes.contains_key(node),
        "invalid board event identity or unknown destination"
    );
    Ok(node)
}

struct Publication {
    event: Event,
    path: PathBuf,
    digest: String,
}

// A small immutable record survives loss of the inbox file. It also reserves
// the event ID before publication so an interrupted writer can replay the
// original request. Only Eventness carries the body and review reason.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    kind: String,
    from: String,
    to: String,
    task: String,
    attempt: u64,
    assignment: Option<String>,
    result: Option<String>,
    trace_id: String,
    digest: String,
}

impl Stamp {
    fn for_event(event: &Event, digest: String) -> Self {
        Self {
            kind: if event.kind == Kind::Assignment {
                "assignment"
            } else {
                "result"
            }
            .into(),
            from: event.from.clone(),
            to: event.to.clone(),
            task: event.task.clone(),
            attempt: event.attempt,
            assignment: event.assignment.clone(),
            result: None,
            trace_id: event.trace_id.clone(),
            digest,
        }
    }

    fn for_review(event: &Event, trace_id: String, digest: String) -> Self {
        let mut stamp = Self::for_event(event, digest);
        stamp.kind = "review".into();
        stamp.result = Some(event.trace_id.clone());
        stamp.trace_id = trace_id;
        stamp
    }

    fn path(&self) -> Result<PathBuf> {
        let key =
            serde_json::to_vec(&(&self.kind, &self.from, &self.to, &self.task, self.attempt))?;
        Ok(Path::new("records")
            .join(&self.to)
            .join(format!("{:x}.json", Sha256::digest(key))))
    }

    fn read(&self, root: &Path) -> Result<Option<Self>> {
        let path = safe_path(root, &self.path()?)?;
        if !path.try_exists()? {
            return Ok(None);
        }
        Ok(Some(serde_json::from_slice(&read_bytes(&path)?)?))
    }

    fn reserve(&self, root: &Path, confirm: bool) -> Result<()> {
        if let Some(existing) = self.read(root)? {
            ensure!(
                existing == *self,
                "request conflicts with the original immutable operation"
            );
        } else if confirm {
            let path = safe_path(root, &self.path()?)?;
            fs::create_dir_all(path.parent().context("missing records directory")?)?;
            write_new(&path, &serde_json::to_vec(self)?)?;
        }
        Ok(())
    }
}

fn inventory_stamps(root: &Path, key: &str) -> Result<BTreeMap<String, Stamp>> {
    let dir = safe_path(root, &Path::new("records").join(key))?;
    let mut stamps = BTreeMap::new();
    if dir.try_exists()? {
        let mut budget = 0;
        for (index, entry) in fs::read_dir(dir)?.enumerate() {
            ensure!(
                index < 10_000,
                "board operation inventory exceeded entry budget"
            );
            let path = entry?.path();
            let relative = path.strip_prefix(root)?;
            let bytes = read_bytes(&safe_path(root, relative)?)?;
            budget += bytes.len();
            ensure!(
                budget <= MAX_INBOX_BYTES,
                "board operation inventory exceeded byte budget"
            );
            let stamp: Stamp =
                serde_json::from_slice(&bytes).context("malformed board operation record")?;
            ensure!(
                stamp.to == key && stamp.path()? == relative,
                "incorrect operation record route or key"
            );
            ensure!(
                stamps.insert(stamp.trace_id.clone(), stamp).is_none(),
                "duplicate operation identity"
            );
        }
    }
    Ok(stamps)
}

#[derive(Default)]
struct Inbox {
    records: BTreeMap<String, Publication>,
    missing: Vec<Stamp>,
    producers: BTreeMap<String, usize>,
    findings: Vec<Value>,
}

impl Inbox {
    fn load(root: &Path, board: &Board, key: &str) -> Result<Self> {
        let node = board.nodes.get(key).context("unknown board node")?;
        let dir = safe_path(root, &node.inbox)?;
        let prefix = format!("{}.{}.inbox.", board.id, key);
        let mut inbox = Self::default();
        let mut stamps = inventory_stamps(root, key)?;
        let mut bytes_read = 0;
        // Match the topic walk, including extra producer files under the inbox.
        for (index, entry) in walkdir::WalkDir::new(dir)
            .sort_by_file_name()
            .into_iter()
            .enumerate()
        {
            ensure!(index < 10_000, "board inbox exceeded entry budget");
            let entry = entry?;
            if entry.file_type().is_dir() {
                continue;
            }
            let path = entry.path().strip_prefix(root)?;
            let bytes = read_bytes(&safe_path(root, path)?)?;
            bytes_read += bytes.len();
            ensure!(
                bytes_read <= MAX_INBOX_BYTES,
                "board inbox exceeded byte budget"
            );
            let Ok(text) = std::str::from_utf8(&bytes) else {
                continue;
            };
            let ids = producer_ids(text, &prefix, &node.producer_keywords);
            for id in &ids {
                *inbox.producers.entry((*id).to_owned()).or_default() += 1;
            }
            let Some(payload) = text.lines().find_map(|line| line.strip_prefix(EVENT_FIELD)) else {
                if !ids.is_empty() {
                    inbox
                        .findings
                        .push(json!({"path":path,"error":"producer lacks a board event record"}));
                }
                continue;
            };
            let parsed = (|| -> Result<Event> {
                let event: Event = serde_json::from_str(payload)?;
                event.validate(board, key)?;
                ensure!(
                    ids.contains(event.trace_id.as_str()),
                    "publication lacks matching declaration"
                );
                ensure!(
                    node.inbox.join(event.filename()) == path,
                    "publication at unexpected path"
                );
                ensure!(
                    event.file_bytes(node)? == bytes,
                    "publication header or references differ from record"
                );
                let stamp = Stamp::for_event(&event, hash(&bytes));
                ensure!(
                    stamps.get(&event.trace_id) == Some(&stamp),
                    "publication differs from its immutable operation record"
                );
                Ok(event)
            })();
            match parsed {
                Ok(event) => {
                    stamps.remove(&event.trace_id);
                    inbox.records.insert(
                        event.trace_id.clone(),
                        Publication {
                            event,
                            path: path.to_owned(),
                            digest: hash(&bytes),
                        },
                    );
                }
                Err(error) => inbox
                    .findings
                    .push(json!({"path":path,"error":error.to_string()})),
            }
        }
        for stamp in stamps.into_values().filter(|s| s.kind != "review") {
            inbox.findings.push(
                json!({"trace_id":stamp.trace_id,"assignment":stamp.assignment,
                "error":"expected publication is missing or damaged"}),
            );
            inbox.missing.push(stamp);
        }
        for (id, count) in &inbox.producers {
            if *count > 1 {
                inbox
                    .findings
                    .push(json!({"trace_id":id,"error":"multiple producers","count":count}));
            }
        }
        Ok(inbox)
    }

    fn get(&self, id: &str) -> Result<&Publication> {
        ensure!(
            self.producers.get(id) == Some(&1),
            "missing or ambiguous producer for {id}"
        );
        self.records
            .get(id)
            .context("no valid board publication at this trace ID")
    }

    fn assignments<'a>(
        &'a self,
        from: &'a str,
        task: &'a str,
    ) -> impl Iterator<Item = &'a Publication> {
        self.records.values().filter(move |p| {
            p.event.kind == Kind::Assignment && p.event.from == from && p.event.task == task
        })
    }

    fn current(&self, assignment: &Publication) -> Result<()> {
        let a = &assignment.event;
        ensure!(a.kind == Kind::Assignment, "expected an assignment");
        ensure!(
            !self.missing.iter().any(|s| s.kind == "assignment"
                && s.from == a.from
                && s.task == a.task
                && s.attempt >= a.attempt),
            "current assignment is missing or damaged"
        );
        for other in self.assignments(&a.from, &a.task) {
            ensure!(
                other.event.attempt <= a.attempt,
                "superseded assignment attempt"
            );
            ensure!(
                other.event.attempt != a.attempt || other.event.trace_id == a.trace_id,
                "conflicting assignments for this attempt"
            );
        }
        Ok(())
    }

    fn result_for(&self, assignment: &str) -> Result<Option<&Publication>> {
        ensure!(
            !self
                .missing
                .iter()
                .any(|s| s.kind == "result" && s.assignment.as_deref() == Some(assignment)),
            "expected result is missing or damaged"
        );
        self.published_result(assignment)
    }

    fn published_result(&self, assignment: &str) -> Result<Option<&Publication>> {
        let mut matches = self
            .records
            .values()
            .filter(|p| p.event.assignment.as_deref() == Some(assignment));
        let first = matches.next();
        ensure!(
            matches.next().is_none(),
            "conflicting results for assignment"
        );
        first.map(|p| self.get(&p.event.trace_id)).transpose()
    }
}

// Include every producer alias frozen in the node's topic binding. A second
// file can publish the same ID without carrying structured board metadata.
fn producer_ids<'a>(text: &'a str, prefix: &str, roles: &[String]) -> BTreeSet<&'a str> {
    let mut ids = BTreeSet::new();
    for line in text.lines() {
        let line = line
            .trim()
            .trim_start_matches("//")
            .trim()
            .trim_start_matches('#')
            .trim();
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if roles.iter().any(|p| key.trim().eq_ignore_ascii_case(p)) {
            if let Some(token) = value.split_whitespace().next() {
                ids.extend(token.split(',').filter(|id| id.starts_with(prefix)));
            }
        }
    }
    ids
}

fn event_output(id: &str, path: &Path, confirm: bool) -> Value {
    json!({"trace_id":id,"path":path,"confirmed":confirm})
}

fn publish(root: &Path, board: &Board, mut event: Event, confirm: bool) -> Result<Value> {
    let node = board.nodes.get(&event.to).context("unknown recipient")?;
    event.trace_id = match Stamp::for_event(&event, String::new()).read(root)? {
        Some(existing) => existing.trace_id,
        None => format!("{}.{}.inbox.e{}", board.id, event.to, uuid_hex()?),
    };
    event.validate(board, &event.to)?;
    let path = node.inbox.join(event.filename());
    let bytes = event.file_bytes(node)?;
    let target = safe_path(root, &path)?;
    if target.try_exists()? {
        ensure!(
            read_bytes(&target)? == bytes,
            "conflicting publication at reserved event path"
        );
    }
    Stamp::for_event(&event, hash(&bytes)).reserve(root, confirm)?;
    if confirm {
        fault("board-before-publish")?;
        write_new(&target, &bytes)?;
        fault("board-after-publish")?;
    }
    Ok(event_output(&event.trace_id, &path, confirm))
}

pub fn assign(
    root: &Path,
    board: &Board,
    from: &str,
    to: &str,
    task: &str,
    attempt: u64,
    body: &str,
    confirm: bool,
) -> Result<Value> {
    valid_input(task, attempt, body)?;
    edge(board, from, to)?;
    let inbox = Inbox::load(root, board, to)?;
    ensure!(
        !inbox.missing.iter().any(|s| s.kind == "assignment"
            && s.from == from
            && s.task == task
            && s.attempt > attempt),
        "superseded assignment attempt"
    );
    let mut replay = None;
    for previous in inbox.assignments(from, task) {
        ensure!(
            attempt >= previous.event.attempt,
            "superseded assignment attempt"
        );
        if attempt == previous.event.attempt {
            ensure!(
                replay.is_none() && previous.event.body == body,
                "conflicting assignment attempt"
            );
            inbox.get(&previous.event.trace_id)?;
            replay = Some(previous);
        }
    }
    if let Some(p) = replay {
        return Ok(event_output(&p.event.trace_id, &p.path, confirm));
    }
    publish(
        root,
        board,
        Event {
            board: board.id.clone(),
            trace_id: String::new(),
            kind: Kind::Assignment,
            from: from.into(),
            to: to.into(),
            task: task.into(),
            attempt,
            body: body.into(),
            assignment: None,
            assignment_hash: None,
            evidence: BTreeMap::new(),
        },
        confirm,
    )
}

fn evidence_hashes(root: &Path, paths: &[PathBuf]) -> Result<BTreeMap<String, String>> {
    ensure!(paths.len() <= 64, "at most 64 evidence references allowed");
    let mut map = BTreeMap::new();
    let mut budget = 0;
    for path in paths {
        let location = safe_path(root, path)?;
        let first = location
            .strip_prefix(root)?
            .components()
            .next()
            .context("empty evidence path")?;
        ensure!(
            !first
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(".recur"),
            "private evidence path"
        );
        let bytes = read_bytes(&location)?;
        budget += bytes.len();
        ensure!(
            budget <= MAX_INBOX_BYTES / 2,
            "evidence exceeded byte budget"
        );
        let relative = location
            .strip_prefix(root)?
            .to_str()
            .context("evidence path is not UTF-8")?
            .replace(std::path::MAIN_SEPARATOR, "/");
        ensure!(
            map.insert(relative, hash(&bytes)).is_none(),
            "duplicate evidence reference"
        );
    }
    Ok(map)
}

fn check_result(root: &Path, publication: &Publication, assignment: &Publication) -> Result<()> {
    let r = &publication.event;
    let a = &assignment.event;
    ensure!(
        r.kind == Kind::Result
            && r.assignment.as_deref() == Some(&a.trace_id)
            && r.assignment_hash.as_deref() == Some(&assignment.digest)
            && r.from == a.to
            && r.to == a.from
            && r.task == a.task
            && r.attempt == a.attempt,
        "result does not match assignment contents, route or attempt"
    );
    let paths: Vec<_> = r.evidence.keys().map(PathBuf::from).collect();
    ensure!(
        evidence_hashes(root, &paths)? == r.evidence,
        "result evidence changed since publication"
    );
    Ok(())
}

pub fn reply(
    root: &Path,
    board: &Board,
    assignment: &str,
    attempt: u64,
    body: &str,
    evidence: &[PathBuf],
    confirm: bool,
) -> Result<Value> {
    let node = destination(board, assignment)?;
    let inbox = Inbox::load(root, board, node)?;
    let a = inbox.get(assignment)?;
    inbox.current(a)?;
    ensure!(
        a.event.attempt == attempt,
        "result attempt differs from assignment"
    );
    valid_input(&a.event.task, attempt, body)?;
    let evidence = evidence_hashes(root, evidence)?;
    let parent = Inbox::load(root, board, &a.event.from)?;
    if let Some(existing) = parent.published_result(assignment)? {
        check_result(root, existing, a)?;
        ensure!(
            existing.event.body == body && existing.event.evidence == evidence,
            "conflicting result for assignment"
        );
        return Ok(event_output(
            &existing.event.trace_id,
            &existing.path,
            confirm,
        ));
    }
    publish(
        root,
        board,
        Event {
            board: board.id.clone(),
            trace_id: String::new(),
            kind: Kind::Result,
            from: a.event.to.clone(),
            to: a.event.from.clone(),
            task: a.event.task.clone(),
            attempt,
            body: body.into(),
            assignment: Some(assignment.into()),
            assignment_hash: Some(a.digest.clone()),
            evidence,
        },
        confirm,
    )
}

#[derive(PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    trace_id: String,
    board: String,
    recipient: String,
    result: String,
    result_hash: String,
    assignment: String,
    attempt: u64,
    decision: String,
    reason: String,
}

fn receipt_path(result: &str) -> PathBuf {
    let tail = result.rsplit('.').next().unwrap_or_default();
    Path::new("reviews").join(format!("{tail}.md"))
}

fn read_decision(root: &Path, board: &Board, result: &Publication) -> Result<Option<Decision>> {
    let path = safe_path(root, &receipt_path(&result.event.trace_id))?;
    let mut expected = Stamp::for_review(
        &result.event,
        decision_id(board, &result.event.trace_id),
        String::new(),
    );
    let stamp = expected.read(root)?;
    if !path.try_exists()? {
        ensure!(stamp.is_none(), "expected review receipt is missing");
        return Ok(None);
    }
    let bytes = read_bytes(&path)?;
    expected.digest = hash(&bytes);
    ensure!(
        stamp.as_ref() == Some(&expected),
        "review receipt differs from immutable operation record"
    );
    let data = std::str::from_utf8(&bytes)?;
    let (header, line) = data
        .trim_end_matches('\n')
        .split_once('\n')
        .context("malformed decision")?;
    let receipt: Decision = serde_json::from_str(
        line.strip_prefix(REVIEW_FIELD)
            .context("missing decision record")?,
    )?;
    let e = &result.event;
    ensure!(
        header == format!("defines: {}", receipt.trace_id)
            && receipt.trace_id == decision_id(board, &e.trace_id)
            && receipt.board == board.id
            && receipt.recipient == e.to
            && receipt.result == e.trace_id
            && receipt.result_hash == result.digest
            && e.assignment.as_deref() == Some(&receipt.assignment)
            && receipt.attempt == e.attempt
            && matches!(
                receipt.decision.as_str(),
                "reviewed" | "accepted" | "blocked" | "unresolved"
            ),
        "decision does not match board, result or attempt"
    );
    Ok(Some(receipt))
}

fn decision_id(board: &Board, result: &str) -> String {
    format!(
        "{}.reviews.{}",
        board.id,
        result.rsplit('.').next().unwrap_or_default()
    )
}

pub fn review(
    root: &Path,
    board: &Board,
    event: &str,
    decision: &str,
    reason: &str,
    confirm: bool,
) -> Result<Value> {
    let to = destination(board, event)?;
    let inbox = Inbox::load(root, board, to)?;
    let result = inbox.get(event)?;
    let assignment = result
        .event
        .assignment
        .as_deref()
        .context("review requires a result publication")?;
    let sender_inbox = Inbox::load(root, board, &result.event.from)?;
    let a = sender_inbox.get(assignment)?;
    sender_inbox.current(a)?;
    ensure!(
        inbox
            .result_for(assignment)?
            .map(|r| r.event.trace_id.as_str())
            == Some(event),
        "missing result"
    );
    check_result(root, result, a)?;
    let verdict = match decision {
        "accept" | "accepted" => "accepted",
        "block" | "blocked" => "blocked",
        "review" | "reviewed" => "reviewed",
        "unresolved" => "unresolved",
        _ => bail!("decision must be accepted, blocked, reviewed, or unresolved"),
    };
    ensure!(
        !reason.trim().is_empty() && reason.len() <= 64 * 1024,
        "a bounded review reason is required"
    );
    ensure!(
        verdict != "accepted" || !result.event.evidence.is_empty(),
        "acceptance requires evidence"
    );
    let receipt = Decision {
        trace_id: decision_id(board, event),
        board: board.id.clone(),
        recipient: to.into(),
        result: event.into(),
        result_hash: result.digest.clone(),
        assignment: assignment.into(),
        attempt: a.event.attempt,
        decision: verdict.into(),
        reason: reason.into(),
    };
    let path = receipt_path(event);
    let target = safe_path(root, &path)?;
    let data = format!(
        "defines: {}\n{REVIEW_FIELD}{}\n",
        receipt.trace_id,
        serde_json::to_string(&receipt)?
    );
    if target.try_exists()? {
        ensure!(
            read_bytes(&target)? == data.as_bytes(),
            "conflicting review for the same result"
        );
        read_decision(root, board, result)?;
    } else {
        Stamp::for_review(
            &result.event,
            receipt.trace_id.clone(),
            hash(data.as_bytes()),
        )
        .reserve(root, confirm)?;
    }
    if confirm && !target.try_exists()? {
        let folder = target.parent().context("missing review directory")?;
        fs::create_dir_all(folder)?;
        fault("board-before-review")?;
        write_new(&target, data.as_bytes())?;
        fault("board-after-review")?;
    }
    Ok(
        json!({"trace_id":receipt.trace_id,"path":path,"confirmed":confirm,"decision":verdict,"result":event}),
    )
}

pub fn summary(root: &Path, board: &Board) -> Result<Value> {
    let mut inboxes = BTreeMap::new();
    let mut delivered = BTreeMap::new();
    let mut findings = Vec::new();
    for (key, node) in &board.nodes {
        let mut inbox = Inbox::load(root, board, key)?;
        findings.append(&mut inbox.findings);
        delivered.insert(
            key,
            recur::watch_eventness::delivered_ids(root, &node.topic, key)?,
        );
        inboxes.insert(key, inbox);
    }
    let mut tasks = Vec::new();
    for inbox in inboxes.values() {
        for missing in inbox.missing.iter().filter(|s| s.kind == "assignment") {
            tasks.push(json!({"task":missing.task, "from":missing.from, "to":missing.to, "assignment":missing.trace_id,
                "attempt":missing.attempt, "state":"unresolved", "decision":null, "result":null, "review":null,
                "reason":"expected assignment is missing or damaged", "evidence":{}}));
        }
        for publication in inbox.records.values() {
            let a = &publication.event;
            if a.kind != Kind::Assignment {
                continue;
            }
            let mut row = json!({"task":a.task,"assignment":a.trace_id,"attempt":a.attempt,"from":a.from,"to":a.to,
                "path":publication.path,"state":"waiting","result":null,"decision":null,"reason":null,"review":null,
                "evidence":{},"assignment_delivered":delivered[&a.to].contains(&a.trace_id),"result_delivered":false});
            let evaluation = (|| -> Result<()> {
                inbox.get(&a.trace_id)?;
                let superseded = inbox
                    .assignments(&a.from, &a.task)
                    .any(|other| other.event.attempt > a.attempt);
                if !superseded {
                    inbox.current(publication)?;
                }
                if delivered[&a.to].contains(&a.trace_id) {
                    row["state"] = json!("delivered");
                }
                if let Some(p) = inboxes[&a.from].result_for(&a.trace_id)? {
                    row["result"] = json!(p.event.trace_id);
                    row["result_path"] = json!(p.path);
                    row["evidence"] = json!(p.event.evidence);
                    row["result_delivered"] = json!(delivered[&a.from].contains(&p.event.trace_id));
                    if let Some(decision) = read_decision(root, board, p)? {
                        row["state"] = json!(decision.decision);
                        row["decision"] = json!(decision.decision);
                        row["reason"] = json!(decision.reason);
                        row["review"] = json!(decision.trace_id);
                    } else {
                        row["state"] = json!("produced");
                    }
                    check_result(root, p, publication)?;
                }
                if superseded {
                    row["state"] = json!("stale");
                }
                Ok(())
            })();
            if let Err(error) = evaluation {
                findings.push(json!({"assignment":a.trace_id,"error":error.to_string()}));
                row["state"] = json!("unresolved");
            }
            tasks.push(row);
        }
        for p in inbox
            .records
            .values()
            .filter(|p| p.event.kind == Kind::Result)
        {
            let event = &p.event;
            if !inboxes[&event.from]
                .records
                .contains_key(event.assignment.as_deref().unwrap_or_default())
            {
                findings.push(
                    json!({"result":event.trace_id,"error":"result references missing assignment"}),
                );
            }
        }
    }
    Ok(json!({"board":board.id,"label":board.label,"tasks":tasks,"findings":findings}))
}
