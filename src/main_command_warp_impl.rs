//! Read-only eventness warp status queries.

use crate::warp_bubble::{
    validate_warp_ring_map, WarpBubbleMap, WarpRequiredSlice, WarpRingDomain, WarpRingMap,
    WarpRingSubscription, WarpSliceLayer, MAP_VIEW_SCHEMA, MERGE_SCHEMA, SLICE_LAYER_SCHEMA,
};
use anyhow::Context;
use clap::Subcommand;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;
use crate::warp_evidence::SourceFingerprints;

const SCHEMA: &str = "warp-status-v1";
#[cfg(test)]
use crate::warp_bubble::BUBBLE_MAP_SCHEMA;

#[derive(Subcommand)]
pub enum WarpSubcommand {
    /// Inspect asynchronous assignment records; never launches agents
    Dispatch { warp: String },
    /// Show a discovered bubble's progress (including completed bubbles)
    Show { warp: String },
    /// List a discovered bubble's slices, dependencies, and readiness
    Slices { warp: String },
    /// List remaining declared bubbles and rings (the default when no command is given)
    List {
        /// Include completed projections
        #[arg(long)]
        all: bool,
        /// Scan every directory under -d, bypassing discovery roots and exclusions
        #[arg(long)]
        scan_all: bool,
    },
    /// Fingerprint explicitly named evidence inputs (content checksum, not a signature)
    Fingerprint {
        #[arg(required = true)]
        paths: Vec<String>,
    },
    /// Validate a structured external evidence manifest without running its producer
    Evidence {
        path: String,
        #[arg(long)]
        allow_skipped: bool,
    },
    /// Score one lane from its file eventness and trace-id role evidence
    Status {
        /// Lane prefix such as demo.project.good
        lane: String,
    },

    /// Explain the evidence and residuals behind a lane verdict
    Explain {
        /// Lane prefix such as demo.project.good
        lane: String,
    },

    /// Suggest the next read-only management action for a lane
    Next {
        /// Lane prefix such as demo.project.good
        lane: String,
    },

    /// Classify one lane's evidence as collapsible, interesting, blocked, or active
    CollapsePlan {
        /// Lane prefix such as demo.project.good
        lane: String,
    },

    /// Show one declared final Warp bubble map
    Map {
        /// Stable Warp identity such as demo.release
        warp: String,
    },

    /// Compose accepted Slice layers over one final Warp bubble map
    Merge {
        /// Stable Warp identity such as demo.release
        warp: String,
    },

    /// Show the active read-only Warp suffix policy
    Config,
}

type SuffixPolicy = crate::warp_policy::WarpPolicy;

#[derive(Clone, Serialize)]
struct WarpFile {
    path: String,
    state: String,
    age_days: u64,
}

#[derive(Serialize)]
struct TraceIdRoles {
    define: u64,
    consume: u64,
    produce: u64,
    trigger: u64,
}

#[derive(Serialize)]
struct WarpSignal {
    name: String,
    weight: f64,
    evidence: Vec<String>,
}

#[derive(Serialize)]
struct WarpResidual {
    name: String,
    weight: f64,
    evidence: Vec<String>,
    blocker: bool,
}

#[derive(Serialize)]
struct WarpNextAction {
    kind: String,
    lane: String,
    reason: String,
}

#[derive(Serialize)]
struct WarpStatusOutput {
    gate_evidence: Vec<crate::warp_evidence::GateAssessment>,
    recorded_state: String,
    evidence_status: String,
    contract_status: String,
    verdict_scope: &'static str,
    schema: &'static str,
    lane: String,
    scope: String,
    root: String,
    verdict: String,
    objective: f64,
    files: Vec<WarpFile>,
    state_suffixes: BTreeMap<String, u64>,
    state_groups: BTreeMap<String, u64>,
    trace_id_roles: TraceIdRoles,
    signals: Vec<WarpSignal>,
    residuals: Vec<WarpResidual>,
    next_actions: Vec<WarpNextAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bubble: Option<WarpMergeOutput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ring: Option<WarpRingMergeOutput>,
}

#[derive(Serialize)]
struct WarpNextOutput {
    schema: &'static str,
    lane: String,
    verdict: String,
    objective: f64,
    next_actions: Vec<WarpNextAction>,
}

#[derive(Serialize)]
struct WarpCollapsePlanOutput {
    schema: &'static str,
    lane: String,
    scope: String,
    verdict: String,
    objective: f64,
    collapse_known: Vec<WarpFile>,
    preserve_interesting: Vec<WarpFile>,
    blockers: Vec<WarpFile>,
    ambiguous: Vec<WarpFile>,
}

#[derive(Serialize)]
struct WarpConfigOutput {
    schema: &'static str,
    root: String,
    active_suffixes: Vec<String>,
    policy_source: String,
    field_sources: BTreeMap<String, String>,
    complete_suffixes: Vec<String>,
    interesting_suffixes: Vec<String>,
    blocked_suffixes: Vec<String>,
    removal: crate::warp_policy::WarpRemovalPolicy,
    removal_guards_enforced: bool,
}

#[derive(Clone)]
struct LocatedWarpLayer {
    path: String,
    layer: WarpSliceLayer,
}

#[derive(Serialize)]
struct WarpMapOutput {
    schema: &'static str,
    warp_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    bubble_uuid: Option<String>,
    root: String,
    manifest: String,
    manifest_schema: String,
    required_slices: Vec<WarpRequiredSlice>,
}

#[derive(Clone, Serialize)]
struct WarpProjectionIssue {
    slice_id: String,
    reason: String,
    evidence: Vec<String>,
}

#[derive(Clone, Serialize)]
struct WarpMergeOutput {
    evidence_status: String,
    contract_status: String,
    gate_evidence: Vec<crate::warp_evidence::GateAssessment>,
    schema: &'static str,
    warp_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    bubble_uuid: Option<String>,
    root: String,
    manifest: String,
    state: String,
    counts: BTreeMap<String, usize>,
    covered: Vec<String>,
    pending: Vec<String>,
    blocked: Vec<WarpProjectionIssue>,
    stale_contract: Vec<WarpProjectionIssue>,
    conflicts: Vec<WarpProjectionIssue>,
    layers: Vec<String>,
}

#[derive(Serialize)]
struct WarpRingMapOutput {
    schema: &'static str,
    warp_id: String,
    root: String,
    manifest: String,
    manifest_schema: String,
    coordinator_domain: String,
    projection_depth: usize,
    domains: Vec<WarpRingDomain>,
    subscriptions: Vec<WarpRingSubscription>,
}

#[derive(Clone, Debug, Serialize)]
struct WarpRingDomainProjection {
    domain_id: String,
    relative_root: String,
    role: String,
    warp_id: String,
    state: String,
    required_state: Option<String>,
    child_state_satisfied: bool,
    parent_acceptance: String,
}

#[derive(Clone, Debug, Serialize)]
struct WarpRingSubscriptionProjection {
    subscription_id: String,
    source_domain: String,
    target_domain: String,
    direction: String,
    state: String,
}

#[derive(Clone, Debug, Serialize)]
struct WarpRingMergeOutput {
    schema: &'static str,
    warp_id: String,
    root: String,
    manifest: String,
    state: String,
    coordinator_domain: String,
    projection_depth: usize,
    counts: BTreeMap<String, usize>,
    domains: Vec<WarpRingDomainProjection>,
    subscriptions: Vec<WarpRingSubscriptionProjection>,
}

pub fn execute(command: WarpSubcommand, dir: PathBuf, json: bool) -> anyhow::Result<()> {
    let root = resolve_root(dir)?;
    match command {
        WarpSubcommand::Dispatch { warp } => {
            println!("{}", serde_json::to_string_pretty(&crate::warp_dispatch::inspect(&root, &warp)?)?);
            Ok(())
        }
        WarpSubcommand::Show { warp } | WarpSubcommand::Slices { warp } => {
            let output = bubble_progress(&root, &warp)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&output)?);
            } else {
                println!(
                    "{}: {} (evidence: {})",
                    warp,
                    output["state"].as_str().unwrap_or("unknown"),
                    output["evidence_status"].as_str().unwrap_or("unknown")
                );
                println!(
                    "Current slice: {}",
                    output["current_slice"].as_str().unwrap_or("not declared")
                );
                println!("Counts: {}", output["counts"]);
                for slice in output["slices"].as_array().context("missing slices")? {
                    println!(
                        "  {}  {}  ready={}  depends_on={}",
                        slice["slice_id"].as_str().unwrap_or(""),
                        slice["state"].as_str().unwrap_or(""),
                        slice["ready"],
                        slice["depends_on"]
                    );
                }
                for warning in output["warnings"].as_array().context("missing warnings")? {
                    println!("Warning: {}", warning.as_str().unwrap_or(""));
                }
            }
            Ok(())
        }
        WarpSubcommand::List { all, scan_all } => {
            emit_list(&list_warps(&root, all, scan_all)?, json)
        }
        WarpSubcommand::Fingerprint { paths } => {
            let mut files = BTreeMap::new();
            for path in paths {
                let resolved = crate::warp_evidence::contained_file(&root, &path)?;
                files.insert(
                    path,
                    crate::warp_evidence::fingerprint(&fs::read(resolved)?),
                );
            }
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"schema":"warp-content-fingerprints-v1","algorithm":"fnv1a64","files":files})
                )?
            );
            Ok(())
        }
        WarpSubcommand::Evidence {
            path,
            allow_skipped,
        } => {
            let result = crate::warp_evidence::assess(
                &root,
                &format!("evidence:{path}"),
                &crate::warp_evidence::GateRule {
                    kind: String::new(),
                    allow_skipped,
                },
            );
            println!("{}", serde_json::to_string_pretty(&result)?);
            Ok(())
        }
        WarpSubcommand::Status { lane } => {
            let output = status(&root, &lane)?;
            emit(&output, json)
        }
        WarpSubcommand::Explain { lane } => {
            let output = status(&root, &lane)?;
            emit_explain(&output, json)
        }
        WarpSubcommand::Next { lane } => {
            let output = status(&root, &lane)?;
            emit_next(&output, json)
        }
        WarpSubcommand::CollapsePlan { lane } => {
            let output = collapse_plan(&root, &lane)?;
            emit_collapse_plan(&output, json)
        }
        WarpSubcommand::Map { warp } => {
            if let Some(output) = ring_map(&root, &warp)? {
                emit_ring_map(&output, json)
            } else {
                let output = bubble_map(&root, &warp)?;
                emit_map(&output, json)
            }
        }
        WarpSubcommand::Merge { warp } => {
            if let Some(output) = merge_ring(&root, &warp)? {
                emit_ring_merge(&output, json)
            } else {
                let output = merge_bubble(&root, &warp)?;
                emit_merge(&output, json)
            }
        }
        WarpSubcommand::Config => {
            let output = config(&root)?;
            emit_config(&output, json)
        }
    }
}

// defines: recur.warp.discovery.inventory deterministic read-only manifest discovery
pub fn bubble_progress(root: &Path, warp: &str) -> anyhow::Result<serde_json::Value> {
    let root = fs::canonicalize(root)?;
    let policy = crate::warp_discovery::DiscoveryPolicy::load(&root, false)?;
    let candidates = discover_warps(&root, &policy, Some(warp))?;
    anyhow::ensure!(
        !candidates.is_empty(),
        "Warp '{warp}' not found within discovery scope"
    );
    anyhow::ensure!(
        candidates.len() == 1,
        "ambiguous Warp identity '{warp}'; narrow -d to one manifest directory"
    );
    let mut source = SourceFingerprints::default();
    let ((_, scope), manifests) = candidates.into_iter().next().context("missing Warp candidate")?;
    if manifests.iter().any(|path| path.ends_with(".warp-ring.json")) {
        merge_ring_inner(&scope, warp, None, &mut BTreeSet::new(), true, &root, &mut source)
            .and_then(|ring| ring.context("ring map disappeared during discovery"))
            .map_err(|error| anyhow::anyhow!("Warp discovery error: {}", serde_json::json!(format!("{error:#}"))))?;
        anyhow::bail!("show/slices inspect bubbles; use warp merge for ring domain progress");
    }
    let (map, raw, projection) = (|| {
        checked_warp_id(warp)?;
        let (manifest, map) = load_bubble_map_scoped(&scope, warp, true)?
            .context("bubble map disappeared during discovery")?;
        let raw: serde_json::Value = serde_json::from_slice(&fs::read(scope.join(&manifest))?)?;
        let projection = compose_bubble_scoped(
            &root, &scope, manifest, map.clone(), load_warp_layers_scoped(&scope, warp, true)?, &mut source,
        )?;
        Ok::<_, anyhow::Error>((map, raw, projection))
    })()
    .map_err(|error| anyhow::anyhow!("Warp discovery error: {}", serde_json::json!(format!("{error:#}"))))?;
    let mut ready = Vec::new();
    let mut slices = Vec::new();
    for slice in &map.required_slices {
        let id = &slice.slice_id;
        let state = if projection.conflicts.iter().any(|i| &i.slice_id == id) {
            "conflicting"
        } else if projection.stale_contract.iter().any(|i| &i.slice_id == id) {
            "stale_contract"
        } else if projection.blocked.iter().any(|i| &i.slice_id == id) {
            "blocked"
        } else if projection.covered.contains(id) {
            "complete"
        } else {
            "pending"
        };
        let is_ready = state == "pending"
            && projection.conflicts.is_empty()
            && slice
                .depends_on
                .iter()
                .all(|dep| projection.covered.contains(dep));
        if is_ready {
            ready.push(id.clone());
        }
        let mut item = serde_json::to_value(slice)?;
        item["state"] = state.into();
        item["ready"] = is_ready.into();
        slices.push(item);
    }
    let mut warnings = Vec::new();
    let current = raw
        .get("current_slice")
        .and_then(|v| v.as_str())
        .filter(|id| {
            let valid = ready.iter().any(|r| r == id);
            // defines: main.command.usability.quick_fixes.settled_slice
            let settled = projection.state == "complete"
                && map.required_slices.iter().any(|slice| slice.slice_id == *id);
            if !valid && !settled {
                warnings.push(format!(
                    "Declared current_slice '{id}' is no longer ready; selection not inferred."
                ));
            }
            valid
        });
    let mut output = serde_json::to_value(&projection)?;
    output["schema"] = "warp-progress-v1".into();
    output["goal"] = raw["goal"].clone();
    output["current_slice"] = serde_json::to_value(current)?;
    output["ready_slices"] = serde_json::to_value(ready)?;
    output["completed_slices"] = serde_json::to_value(&projection.covered)?;
    output["slices"] = slices.into();
    output["warnings"] = serde_json::to_value(warnings)?;
    Ok(output)
}

type WarpCandidates = BTreeMap<(String, PathBuf), BTreeSet<String>>;

fn discover_warps(
    root: &Path,
    policy: &crate::warp_discovery::DiscoveryPolicy,
    selected: Option<&str>,
) -> anyhow::Result<WarpCandidates> {
    let mut candidates = WarpCandidates::new();
    for scan_root in &policy.roots {
        for entry in WalkDir::new(scan_root)
            .into_iter()
            .filter_entry(|e| policy.keep(e))
        {
            let entry = entry
                .with_context(|| format!("failed to scan Warp root '{}'", scan_root.display()))?;
            if !entry.file_type().is_file() {
                continue;
            }
            let Some(name) = entry.file_name().to_str() else {
                continue;
            };
            if let Some(id) = name
                .strip_suffix(".warp-map.json")
                .or_else(|| name.strip_suffix(".warp-ring.json"))
            {
                if selected.is_some_and(|warp| warp != id) {
                    continue;
                }
                let scope = entry
                    .path()
                    .parent()
                    .context("manifest has no parent")?
                    .to_path_buf();
                candidates
                    .entry((id.to_string(), scope))
                    .or_default()
                    .insert(normalize_path(
                        entry.path().strip_prefix(root).unwrap_or(entry.path()),
                    ));
            }
        }
    }
    Ok(candidates)
}

fn list_warps(root: &Path, all: bool, scan_all: bool) -> anyhow::Result<serde_json::Value> {
    let root = fs::canonicalize(root)?;
    let policy = crate::warp_discovery::DiscoveryPolicy::load(&root, scan_all)?;
    let candidates = discover_warps(&root, &policy, None)?;
    let discovered = candidates.len();
    let mut entries = Vec::new();
    let mut errors = 0;
    let mut source = SourceFingerprints::default();
    for ((id, scope), manifest_set) in candidates {
        let manifests: Vec<String> = manifest_set.into_iter().collect();
        let ring_count = manifests
            .iter()
            .filter(|p| p.ends_with(".warp-ring.json"))
            .count();
        let bubble_count = manifests.len() - ring_count;
        let projection = (|| -> anyhow::Result<serde_json::Value> {
            checked_warp_id(&id)?;
            anyhow::ensure!(
                ring_count <= 1 && bubble_count <= 1,
                "ambiguous Warp identity: multiple manifests: {}",
                manifests.join(", ")
            );
            if ring_count == 1 {
                Ok(serde_json::to_value(
                    merge_ring_inner(&scope, &id, None, &mut BTreeSet::new(), true, &root, &mut source)?
                        .context("ring map disappeared during discovery")?,
                )?)
            } else {
                let (manifest, map) = load_bubble_map_scoped(&scope, &id, true)?
                    .context("bubble map disappeared during discovery")?;
                Ok(serde_json::to_value(compose_bubble_scoped(
                    &root,
                    &scope,
                    manifest,
                    map,
                    load_warp_layers_scoped(&scope, &id, true)?,
                    &mut source,
                )?)?)
            }
        })();
        match projection {
            Ok(p) => {
                if all || p["state"] != "complete" {
                    entries.push(serde_json::json!({
                        "warp_id": id, "scope": normalize_path(&scope), "manifests": manifests, "state": p["state"],
                        "kind": if ring_count == 1 { "ring" } else { "bubble" },
                        "counts": p["counts"], "evidence_status": p["evidence_status"],
                        "contract_status": p["contract_status"], "error": null
                    }));
                }
            }
            Err(error) => {
                errors += 1;
                entries.push(serde_json::json!({
                    "warp_id": id, "scope": normalize_path(&scope), "manifests": manifests, "state": "error",
                    "kind": "unresolved", "counts": null, "evidence_status": null,
                    "contract_status": null, "error": format!("{error:#}")
                }));
            }
        }
    }
    Ok(serde_json::json!({
        "schema": "warp-list-v1", "root": root.display().to_string(),
        "filter": if all { "all" } else { "remaining" }, "discovery_policy": policy,
        "discovered": discovered, "listed": entries.len(), "errors": errors,
        "entries": entries
    }))
}

fn emit_list(output: &serde_json::Value, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!(
        "Warp bubbles ({}) in {}",
        output["filter"].as_str().unwrap_or("remaining"),
        output["root"]
    );
    let entries = output["entries"].as_array().expect("inventory entries");
    if entries.is_empty() {
        println!("No matching Warp bubbles.");
    }
    for entry in entries {
        println!("\n[warps.{}]", entry["warp_id"]);
        println!("state = {}", entry["state"]);
        println!("kind = {}", entry["kind"]);
        let counts = &entry["counts"];
        for (label, key) in [
            ("completed", "covered"),
            ("required", "required"),
            ("pending", "pending"),
            ("blocked", "blocked"),
            ("conflicting", "conflicting"),
            ("stale_contract", "stale_contract"),
        ] {
            let value = counts
                .get(key)
                .filter(|v| entry["kind"] == "bubble" && v.is_number())
                .cloned()
                .unwrap_or_else(|| serde_json::json!("unknown"));
            println!("{label} = {value}");
        }
        if entry["kind"] == "ring" {
            if let Some(counts) = counts.as_object() {
                for (key, value) in counts {
                    println!("ring.{} = {}", serde_json::to_string(key)?, value);
                }
            }
        }
        println!(
            "evidence = {}",
            entry["evidence_status"]
                .as_str()
                .map(serde_json::Value::from)
                .unwrap_or_else(|| serde_json::json!("unassessed"))
        );
        println!(
            "contract = {}",
            entry["contract_status"]
                .as_str()
                .map(serde_json::Value::from)
                .unwrap_or_else(|| serde_json::json!("unassessed"))
        );
        println!("scope = {}", entry["scope"]);
        println!("manifests = {}", entry["manifests"]);
        if let Some(error) = entry["error"].as_str() {
            println!("error = {}", serde_json::json!(format!("error: {error}")));
        }
    }
    println!(
        "{} listed / {} discovered; {} errors",
        output["listed"], output["discovered"], output["errors"]
    );
    Ok(())
}

/// Pure reconciliation over explicit capsule fields; authored prose is unassessed.
pub fn reconcile(
    root: &Path,
    warp: &str,
    observed: Option<&str>,
    next: Option<&str>,
) -> anyhow::Result<serde_json::Value> {
    let projection = merge_bubble(root, warp)?;
    let mut warnings = Vec::new();
    if observed == Some("complete") && projection.state != "complete" {
        warnings.push(
            "observed.state=complete conflicts with unresolved map receipts or gates".to_string(),
        );
    }
    if observed == Some("verified")
        && (projection.state != "complete"
            || projection.contract_status != "checked-gates-satisfied")
    {
        warnings.push("observed.state=verified is not supported by checked map gates".to_string());
    }
    if let Some(next) = next.filter(|s| !s.is_empty() && *s != "none") {
        if projection.state == "complete" {
            warnings.push(format!(
                "readiness.slice={next} is stale: all required slices are recorded complete"
            ));
        } else if projection.covered.iter().any(|s| s == next) {
            warnings.push(format!(
                "readiness.slice={next} already has accepted coverage"
            ));
        } else if !projection.pending.iter().any(|s| s == next)
            && !projection.blocked.iter().any(|s| s.slice_id == next)
            && !projection.stale_contract.iter().any(|s| s.slice_id == next)
        {
            warnings.push(format!(
                "readiness.slice={next} is not a recognized unresolved slice"
            ));
        }
    }
    if observed.is_some_and(|s| !matches!(s, "pending" | "complete" | "verified")) {
        warnings.push("unsupported observed.state; use pending, complete, or verified".into());
    }
    Ok(
        serde_json::json!({"schema":"warp-reconciliation-v1","warp_id":warp,
        "projection":projection,"warnings":warnings,"narrative":"unassessed; only explicit observed.state and readiness.slice are compared",
        "suggested_fields":{"observed.state":if projection.state == "complete" {"complete"} else {"pending"},
            "readiness.slice":projection.pending.first().map(String::as_str).unwrap_or("none")},
        "mutation":"none"}),
    )
}

fn collapse_plan(root: &Path, lane: &str) -> anyhow::Result<WarpCollapsePlanOutput> {
    let status = status(root, lane)?;
    let policy = load_suffix_policy(root)?;
    let mut collapse_known = Vec::new();
    let mut preserve_interesting = Vec::new();
    let mut blockers = Vec::new();
    let mut ambiguous = Vec::new();

    for file in &status.files {
        let absolute = root.join(&file.path);
        let text = fs::read_to_string(&absolute)
            .with_context(|| format!("failed to read '{}'", absolute.display()))?;
        let group = group_for_state(&file.state, &policy);
        if group == "blocked" || file_contains_blocker(&text) {
            blockers.push(file.clone());
        } else if group == "complete" {
            collapse_known.push(file.clone());
        } else if group == "interesting" {
            preserve_interesting.push(file.clone());
        } else {
            ambiguous.push(file.clone());
        }
    }

    Ok(WarpCollapsePlanOutput {
        schema: "warp-collapse-plan-v1",
        lane: status.lane,
        scope: status.scope,
        verdict: status.verdict,
        objective: status.objective,
        collapse_known,
        preserve_interesting,
        blockers,
        ambiguous,
    })
}

fn config(root: &Path) -> anyhow::Result<WarpConfigOutput> {
    let policy = load_suffix_policy(root)?;
    Ok(WarpConfigOutput {
        removal: crate::warp_policy::WarpRemovalPolicy::load(root)?,
        removal_guards_enforced: false,
        schema: "warp-config-v1",
        root: root.display().to_string(),
        active_suffixes: policy.active,
        policy_source: policy.source,
        field_sources: policy.field_sources,
        complete_suffixes: policy.complete,
        interesting_suffixes: policy.interesting,
        blocked_suffixes: policy.blocked,
    })
}

fn resolve_root(dir: PathBuf) -> anyhow::Result<PathBuf> {
    let root = if dir.is_absolute() {
        dir
    } else {
        std::env::current_dir()?.join(dir)
    };
    if !root.is_dir() {
        anyhow::bail!("invalid --dir '{}': directory not found", root.display());
    }
    Ok(root)
}

fn bubble_map(root: &Path, raw_warp: &str) -> anyhow::Result<WarpMapOutput> {
    let warp = checked_warp_id(raw_warp)?;
    let (manifest, map) = load_bubble_map(root, warp)?.ok_or_else(|| {
        anyhow::anyhow!(
            "no Warp bubble map found for '{}'; expected '{}.warp-map.json'",
            warp,
            warp
        )
    })?;
    Ok(WarpMapOutput {
        schema: MAP_VIEW_SCHEMA,
        warp_id: map.warp_id,
        bubble_uuid: map.bubble_uuid,
        root: root.display().to_string(),
        manifest,
        manifest_schema: map.schema,
        required_slices: map.required_slices,
    })
}

fn merge_bubble(root: &Path, raw_warp: &str) -> anyhow::Result<WarpMergeOutput> {
    let warp = checked_warp_id(raw_warp)?;
    let (manifest, map) = load_bubble_map(root, warp)?.ok_or_else(|| {
        anyhow::anyhow!(
            "no Warp bubble map found for '{}'; expected '{}.warp-map.json'",
            warp,
            warp
        )
    })?;
    let layers = load_warp_layers(root, warp)?;
    compose_bubble_scoped(root, root, manifest, map, layers, &mut SourceFingerprints::default())
}

fn ring_map(root: &Path, raw_warp: &str) -> anyhow::Result<Option<WarpRingMapOutput>> {
    let warp = checked_warp_id(raw_warp)?;
    let Some((manifest, map)) = load_ring_map(root, warp)? else {
        return Ok(None);
    };
    Ok(Some(WarpRingMapOutput {
        schema: "warp-ring-map-view-v1",
        warp_id: map.warp_id,
        root: root.display().to_string(),
        manifest,
        manifest_schema: map.schema,
        coordinator_domain: map.coordinator_domain,
        projection_depth: map.projection_depth,
        domains: map.domains,
        subscriptions: map.subscriptions,
    }))
}

fn load_ring_map(root: &Path, warp: &str) -> anyhow::Result<Option<(String, WarpRingMap)>> {
    load_ring_map_scoped(root, warp, false)
}

fn load_ring_map_scoped(
    root: &Path,
    warp: &str,
    local: bool,
) -> anyhow::Result<Option<(String, WarpRingMap)>> {
    let expected_name = format!("{warp}.warp-ring.json");
    let mut matches = Vec::new();
    let exclusions = recursive_exclusions(root, local)?;
    for entry in WalkDir::new(root)
        .max_depth(if local { 1 } else { usize::MAX })
        .into_iter()
        .filter_entry(|entry| crate::warp_discovery::keep_entry(entry, &exclusions))
        .filter_map(Result::ok)
    {
        if entry.file_type().is_file() && entry.file_name().to_str() == Some(&expected_name) {
            matches.push(entry.path().to_path_buf());
        }
    }
    matches.sort();
    if matches.len() > 1 {
        anyhow::bail!(
            "multiple Warp ring maps found for '{}': {}",
            warp,
            matches
                .iter()
                .map(|path| normalize_path(path.strip_prefix(root).unwrap_or(path)))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    let Some(path) = matches.pop() else {
        return Ok(None);
    };
    let text = fs::read_to_string(&path)
        .with_context(|| format!("failed to read '{}'", path.display()))?;
    let map: WarpRingMap = serde_json::from_str(&text)
        .with_context(|| format!("failed to parse Warp ring map '{}'", path.display()))?;
    validate_warp_ring_map(&map, warp)
        .map_err(anyhow::Error::msg)
        .with_context(|| format!("invalid Warp ring map '{}'", path.display()))?;
    let relative = normalize_path(path.strip_prefix(root).unwrap_or(&path));
    Ok(Some((relative, map)))
}

fn merge_ring(root: &Path, raw_warp: &str) -> anyhow::Result<Option<WarpRingMergeOutput>> {
    let warp = checked_warp_id(raw_warp)?;
    let canonical_root = fs::canonicalize(root)
        .with_context(|| format!("failed to resolve Warp ring root '{}'", root.display()))?;
    let mut visited = BTreeSet::new();
    merge_ring_inner(&canonical_root, warp, None, &mut visited, false, &canonical_root, &mut SourceFingerprints::default())
}

fn merge_ring_inner(
    root: &Path,
    warp: &str,
    remaining_depth: Option<usize>,
    visited: &mut BTreeSet<(PathBuf, String)>,
    local: bool,
    requested_root: &Path,
    source: &mut SourceFingerprints,
) -> anyhow::Result<Option<WarpRingMergeOutput>> {
    let Some((manifest, map)) = load_ring_map_scoped(root, warp, local)? else {
        return Ok(None);
    };
    let allowed_depth = remaining_depth
        .map(|remaining| remaining.min(map.projection_depth))
        .unwrap_or(map.projection_depth);
    if allowed_depth == 0 {
        anyhow::bail!(
            "Warp ring projection depth exhausted at '{}@{}'",
            warp,
            root.display()
        );
    }
    let key = (root.to_path_buf(), warp.to_string());
    if !visited.insert(key.clone()) {
        anyhow::bail!("Warp ring cycle detected at '{}@{}'", warp, root.display());
    }

    let (coordinator_projection, coordinator_layers) = match load_bubble_map_scoped(root, warp, local)? {
        Some((manifest, map)) => {
            let layers = load_warp_layers_scoped(root, warp, local)?;
            let projection = compose_bubble_scoped(requested_root, root, manifest, map, layers.clone(), source)?;
            (Some(projection), layers)
        }
        None => (None, Vec::new()),
    };
    let mut domains = Vec::new();
    let mut exploded = false;
    let mut blocked = false;
    let mut complete = 0usize;

    for domain in &map.domains {
        if domain.domain_id == map.coordinator_domain {
            let state = coordinator_projection
                .as_ref()
                .map(|projection| projection.state.clone())
                .unwrap_or_else(|| "missing".to_string());
            exploded |= state == "exploded";
            blocked |= state == "blocked";
            let satisfied = coordinator_projection.is_some()
                && domain
                    .required_state
                    .as_deref()
                    .map(|required| required == state)
                    .unwrap_or(true);
            if satisfied {
                complete += 1;
            }
            domains.push(WarpRingDomainProjection {
                domain_id: domain.domain_id.clone(),
                relative_root: domain.relative_root.clone(),
                role: domain.role.clone(),
                warp_id: domain.warp_id.clone(),
                state,
                required_state: domain.required_state.clone(),
                child_state_satisfied: satisfied,
                parent_acceptance: "not-required".to_string(),
            });
            continue;
        }

        let child_root = contained_domain_root(root, &domain.relative_root)?;
        let child_state = if let Some(projection) = merge_ring_inner(
            &child_root,
            &domain.warp_id,
            Some(allowed_depth - 1),
            visited,
            local,
            requested_root,
            source,
        )? {
            projection.state
        } else if let Some((child_manifest, child_map)) =
            load_bubble_map_scoped(&child_root, &domain.warp_id, local)?
        {
            compose_bubble_scoped(
                requested_root,
                &child_root,
                child_manifest,
                child_map,
                load_warp_layers_scoped(&child_root, &domain.warp_id, local)?,
                source,
            )?
            .state
        } else {
            "missing".to_string()
        };
        let state_satisfied = domain
            .required_state
            .as_deref()
            .map(|required| required == child_state)
            .unwrap_or(true);
        let acceptance =
            parent_acceptance_state(&coordinator_layers, domain, coordinator_projection.as_ref());
        let accepted = acceptance == "accepted" || acceptance == "not-required";
        let ready = state_satisfied && accepted;
        exploded |= child_state == "exploded" || acceptance == "stale-public-contract";
        blocked |= child_state == "blocked" || !accepted;
        if ready {
            complete += 1;
        }
        domains.push(WarpRingDomainProjection {
            domain_id: domain.domain_id.clone(),
            relative_root: domain.relative_root.clone(),
            role: domain.role.clone(),
            warp_id: domain.warp_id.clone(),
            state: child_state,
            required_state: domain.required_state.clone(),
            child_state_satisfied: state_satisfied,
            parent_acceptance: acceptance,
        });
    }
    visited.remove(&key);

    let subscriptions = map
        .subscriptions
        .iter()
        .map(|subscription| project_subscription(root, &map, subscription))
        .collect::<anyhow::Result<Vec<_>>>()?;
    blocked |= subscriptions
        .iter()
        .any(|subscription| matches!(subscription.state.as_str(), "stale" | "rejected"));
    let state = if exploded {
        "exploded"
    } else if blocked {
        "blocked"
    } else if complete == map.domains.len() {
        "complete"
    } else {
        "incomplete"
    };
    let counts = BTreeMap::from([
        ("domains".to_string(), map.domains.len()),
        ("ready".to_string(), complete),
        ("pending".to_string(), map.domains.len() - complete),
        ("subscriptions".to_string(), subscriptions.len()),
    ]);
    Ok(Some(WarpRingMergeOutput {
        schema: "warp-ring-projection-v1",
        warp_id: map.warp_id,
        root: root.display().to_string(),
        manifest,
        state: state.to_string(),
        coordinator_domain: map.coordinator_domain,
        projection_depth: allowed_depth,
        counts,
        domains,
        subscriptions,
    }))
}

fn project_subscription(
    root: &Path,
    map: &WarpRingMap,
    subscription: &WarpRingSubscription,
) -> anyhow::Result<WarpRingSubscriptionProjection> {
    let target = map
        .domains
        .iter()
        .find(|domain| domain.domain_id == subscription.target_domain)
        .expect("ring validation guarantees subscription endpoints");
    let target_root = if target.domain_id == map.coordinator_domain {
        root.to_path_buf()
    } else {
        contained_domain_root(root, &target.relative_root)?
    };
    let status_path = target_root.join(".recur").join("watch").join(format!(
        "recur-watch.{}.status.current.md",
        subscription.subscription_id
    ));
    let state = if !status_path.is_file() {
        "declared"
    } else {
        let text = fs::read_to_string(&status_path)
            .with_context(|| format!("failed to read '{}'", status_path.display()))?;
        let fields = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| {
                (
                    key.trim().to_ascii_lowercase(),
                    value.trim().trim_matches('"').to_string(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        if fields.get("ack").map(String::as_str) != Some("accepted") {
            "rejected"
        } else if fields
            .get("last_event_at")
            .and_then(|stamp| stamp.strip_prefix("unix:"))
            .and_then(|seconds| seconds.parse::<u64>().ok())
            .is_some_and(|seconds| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .saturating_sub(seconds)
                    > subscription.freshness_seconds
            })
        {
            "stale"
        } else {
            "accepted"
        }
    };
    Ok(WarpRingSubscriptionProjection {
        subscription_id: subscription.subscription_id.clone(),
        source_domain: subscription.source_domain.clone(),
        target_domain: subscription.target_domain.clone(),
        direction: subscription.direction.clone(),
        state: state.to_string(),
    })
}

fn contained_domain_root(root: &Path, relative_root: &str) -> anyhow::Result<PathBuf> {
    let relative = Path::new(relative_root);
    if relative.is_absolute() {
        anyhow::bail!(
            "Warp domain root '{}' escapes ring root '{}'",
            relative_root,
            root.display()
        );
    }
    let candidate = root.join(relative);
    let canonical = fs::canonicalize(&candidate).with_context(|| {
        format!(
            "failed to resolve Warp domain root '{}'",
            candidate.display()
        )
    })?;
    if !canonical.starts_with(root) {
        anyhow::bail!(
            "Warp domain root '{}' escapes ring root '{}'",
            candidate.display(),
            root.display()
        );
    }
    Ok(canonical)
}

fn parent_acceptance_state(
    layers: &[LocatedWarpLayer],
    domain: &WarpRingDomain,
    coordinator: Option<&WarpMergeOutput>,
) -> String {
    let Some(required) = &domain.parent_acceptance else {
        return "missing".to_string();
    };
    let Some(coordinator) = coordinator else {
        return "missing".to_string();
    };
    if !coordinator.covered.contains(&required.slice_id) {
        return "missing".to_string();
    }
    let accepted = layers.iter().find(|located| {
        located.layer.slice_id == required.slice_id
            && located.layer.contract_hash == required.contract_hash
            && located.layer.result_state.eq_ignore_ascii_case("accepted")
    });
    let Some(accepted) = accepted else {
        return "missing".to_string();
    };
    if let Some(public_hash) = &domain.public_contract_hash {
        if accepted.layer.result_hash != *public_hash {
            return "stale-public-contract".to_string();
        }
    }
    "accepted".to_string()
}

fn checked_warp_id(raw_warp: &str) -> anyhow::Result<&str> {
    let warp = raw_warp.trim();
    if warp.is_empty() {
        anyhow::bail!("Warp identity must not be blank");
    }
    Ok(warp)
}

fn load_bubble_map(root: &Path, warp: &str) -> anyhow::Result<Option<(String, WarpBubbleMap)>> {
    load_bubble_map_scoped(root, warp, false)
}

fn load_bubble_map_scoped(
    root: &Path,
    warp: &str,
    local: bool,
) -> anyhow::Result<Option<(String, WarpBubbleMap)>> {
    let expected_name = format!("{warp}.warp-map.json");
    let mut matches = Vec::new();
    let exclusions = recursive_exclusions(root, local)?;
    for entry in WalkDir::new(root)
        .max_depth(if local { 1 } else { usize::MAX })
        .into_iter()
        .filter_entry(|entry| crate::warp_discovery::keep_entry(entry, &exclusions))
        .filter_map(Result::ok)
    {
        if entry.file_type().is_file() && entry.file_name().to_str() == Some(&expected_name) {
            matches.push(entry.path().to_path_buf());
        }
    }
    matches.sort();
    if matches.len() > 1 {
        anyhow::bail!(
            "multiple Warp bubble maps found for '{}': {}",
            warp,
            matches
                .iter()
                .map(|path| normalize_path(path.strip_prefix(root).unwrap_or(path)))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    let Some(path) = matches.pop() else {
        return Ok(None);
    };
    let text = fs::read_to_string(&path)
        .with_context(|| format!("failed to read '{}'", path.display()))?;
    let map: WarpBubbleMap = serde_json::from_str(&text)
        .with_context(|| format!("failed to parse Warp bubble map '{}'", path.display()))?;
    validate_bubble_map(&map, warp, &path)?;
    let relative = normalize_path(path.strip_prefix(root).unwrap_or(&path));
    Ok(Some((relative, map)))
}

fn validate_bubble_map(map: &WarpBubbleMap, warp: &str, path: &Path) -> anyhow::Result<()> {
    crate::warp_bubble::validate_bubble_map(map, warp, path)
}

fn load_warp_layers(root: &Path, warp: &str) -> anyhow::Result<Vec<LocatedWarpLayer>> {
    load_warp_layers_scoped(root, warp, false)
}

fn load_warp_layers_scoped(
    root: &Path,
    warp: &str,
    local: bool,
) -> anyhow::Result<Vec<LocatedWarpLayer>> {
    let prefix = format!("{warp}.");
    let mut paths = Vec::new();
    let exclusions = recursive_exclusions(root, local)?;
    for entry in WalkDir::new(root)
        .max_depth(if local { 1 } else { usize::MAX })
        .into_iter()
        .filter_entry(|entry| crate::warp_discovery::keep_entry(entry, &exclusions))
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let Some(name) = entry.file_name().to_str() else {
            continue;
        };
        if name.starts_with(&prefix) && name.ends_with(".warp-layer.json") {
            paths.push(entry.path().to_path_buf());
        }
    }
    paths.sort();
    let mut layers = Vec::new();
    for path in paths {
        let text = fs::read_to_string(&path)
            .with_context(|| format!("failed to read '{}'", path.display()))?;
        let layer: WarpSliceLayer = serde_json::from_str(&text)
            .with_context(|| format!("failed to parse Warp Slice layer '{}'", path.display()))?;
        if layer.schema != SLICE_LAYER_SCHEMA {
            anyhow::bail!(
                "unsupported Warp Slice layer schema '{}' in '{}'; expected '{}'",
                layer.schema,
                path.display(),
                SLICE_LAYER_SCHEMA
            );
        }
        if layer.warp_id != warp {
            // A hierarchical child shares the parent's filename prefix, but owns
            // its layers only when an exact, valid sibling declaration proves it.
            // Do not silently discard arbitrary wrong-identity/corrupt records.
            if !layer.slice_id.trim().is_empty()
                && !layer.contract_hash.trim().is_empty()
                && !layer.attempt_id.trim().is_empty()
                && declared_descendant_layer(&path, warp, &layer.warp_id)
            {
                continue;
            }
            anyhow::bail!(
                "Warp identity '{}' in '{}' does not match requested '{}'",
                layer.warp_id,
                path.display(),
                warp
            );
        }
        if layer.slice_id.trim().is_empty()
            || layer.contract_hash.trim().is_empty()
            || layer.attempt_id.trim().is_empty()
        {
            anyhow::bail!(
                "Warp Slice layer '{}' contains a blank Slice, contract, or attempt identity",
                path.display()
            );
        }
        layers.push(LocatedWarpLayer {
            path: normalize_path(path.strip_prefix(root).unwrap_or(&path)),
            layer,
        });
    }
    Ok(layers)
}

fn declared_descendant_layer(path: &Path, requested: &str, owner: &str) -> bool {
    if !owner.starts_with(&format!("{requested}."))
        || !path.file_name().is_some_and(|name| {
            name.to_string_lossy().starts_with(&format!("{owner}."))
        })
        || owner.contains(['/', '\\'])
    {
        return false;
    }
    let Some(directory) = path.parent() else {
        return false;
    };
    let declaration = directory.join(format!("{owner}.warp-map.json"));
    // Symlinks cannot prove local ownership outside the selected evidence root.
    if !fs::symlink_metadata(&declaration)
        .is_ok_and(|metadata| metadata.file_type().is_file())
    {
        return false;
    }
    fs::read_to_string(&declaration)
        .ok()
        .and_then(|text| serde_json::from_str::<WarpBubbleMap>(&text).ok())
        .is_some_and(|map| validate_bubble_map(&map, owner, &declaration).is_ok())
}

/// Compose only explicitly supplied map/layer snapshots for a bounded caller.
/// Checked gates are refused here: their transitive evidence needs its own budget.
pub fn project_snapshot(
    root: &Path,
    manifest: &str,
    map_bytes: &[u8],
    layers: &[(String, Vec<u8>)],
) -> anyhow::Result<serde_json::Value> {
    let map: WarpBubbleMap = serde_json::from_slice(map_bytes)?;
    crate::warp_bubble::validate_bubble_map(&map, &map.warp_id, &root.join(manifest))?;
    anyhow::ensure!(map.required_slices.iter().all(|s| s.evidence_mode != "checked"), "Checked gate projection requires additional evidence; inspect recur warp show with the full evidence root");
    let mut located = Vec::new();
    for (path, bytes) in layers {
        if !Path::new(path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .starts_with(&format!("{}.", map.warp_id))
        {
            continue;
        }
        let layer: WarpSliceLayer = serde_json::from_slice(bytes)?;
        anyhow::ensure!(
            layer.warp_id == map.warp_id,
            "Warp layer identity does not match its filename: {path}"
        );
        if layer.warp_id == map.warp_id {
            anyhow::ensure!(
                layer.schema == SLICE_LAYER_SCHEMA
                    && !layer.slice_id.trim().is_empty()
                    && !layer.attempt_id.trim().is_empty()
                    && !layer.contract_hash.trim().is_empty(),
                "Invalid Warp layer: {path}"
            );
            anyhow::ensure!(!layer.evidence.values().flatten().any(|r| r.starts_with("evidence:")), "External gate evidence requires additional bounded sources; inspect recur warp show with the full evidence root");
            located.push(LocatedWarpLayer {
                path: path.clone(),
                layer,
            });
        }
    }
    Ok(serde_json::to_value(compose_bubble(
        root,
        manifest.into(),
        map,
        located,
        &mut SourceFingerprints::default(),
    ))?)
}

fn compose_bubble_scoped(
    requested: &Path,
    scope: &Path,
    manifest: String,
    map: WarpBubbleMap,
    mut layers: Vec<LocatedWarpLayer>,
    source: &mut SourceFingerprints,
) -> anyhow::Result<WarpMergeOutput> {
    let manifest_path = scope.join(&manifest);
    let root = crate::warp_evidence::resolve_root(requested, &manifest_path, scope)?;
    if root == scope.canonicalize()? {
        return Ok(compose_bubble(scope, manifest, map, layers, source));
    }
    let rebase = |name: &str| -> anyhow::Result<String> {
        let path = scope.join(name).canonicalize()?;
        Ok(normalize_path(path.strip_prefix(&root).context("Warp metadata outside evidence_root")?))
    };
    let manifest = rebase(&manifest)?;
    for layer in &mut layers { layer.path = rebase(&layer.path)?; }
    Ok(compose_bubble(&root, manifest, map, layers, source))
}

fn compose_bubble(
    root: &Path,
    manifest: String,
    map: WarpBubbleMap,
    layers: Vec<LocatedWarpLayer>,
    source: &mut SourceFingerprints,
) -> WarpMergeOutput {
    let mut gate_evidence = Vec::new();
    let required_by_id = map
        .required_slices
        .iter()
        .map(|required| (required.slice_id.clone(), required))
        .collect::<BTreeMap<_, _>>();
    let mut candidates = BTreeSet::new();
    let mut pending = Vec::new();
    let mut blocked = Vec::new();
    let mut stale_contract = Vec::new();
    let mut conflicts = Vec::new();
    let mut by_attempt: BTreeMap<(String, String), Vec<&LocatedWarpLayer>> = BTreeMap::new();
    for layer in &layers {
        by_attempt
            .entry((layer.layer.slice_id.clone(), layer.layer.attempt_id.clone()))
            .or_default()
            .push(layer);
    }
    let mut normalized_layers = Vec::new();
    let mut layer_ids = Vec::new();
    for ((slice_id, attempt_id), attempts) in by_attempt {
        let first = attempts[0];
        if attempts.iter().all(|item| item.layer == first.layer) {
            normalized_layers.push(first);
            layer_ids.push(format!("{}@{}", slice_id, attempt_id));
        } else {
            conflicts.push(WarpProjectionIssue {
                slice_id,
                reason: format!(
                    "attempt '{}' was replayed with incompatible layer content",
                    attempt_id
                ),
                evidence: attempts.iter().map(|item| item.path.clone()).collect(),
            });
        }
    }
    let mut by_slice: BTreeMap<String, Vec<&LocatedWarpLayer>> = BTreeMap::new();
    for layer in normalized_layers {
        by_slice
            .entry(layer.layer.slice_id.clone())
            .or_default()
            .push(layer);
    }

    for (slice_id, located) in &by_slice {
        if !required_by_id.contains_key(slice_id) {
            conflicts.push(WarpProjectionIssue {
                slice_id: slice_id.clone(),
                reason: "completion layer targets a Slice absent from the final bubble map"
                    .to_string(),
                evidence: located.iter().map(|item| item.path.clone()).collect(),
            });
        }
    }

    for required in &map.required_slices {
        let located = by_slice
            .get(&required.slice_id)
            .cloned()
            .unwrap_or_default();
        if located.is_empty() {
            gate_evidence.extend(crate::warp_evidence::gates(
                root,
                required,
                &BTreeMap::new(),
            ));
            pending.push(required.slice_id.clone());
            continue;
        }
        let accepted = located
            .iter()
            .filter(|item| item.layer.result_state.eq_ignore_ascii_case("accepted"))
            .copied()
            .collect::<Vec<_>>();
        let stale = accepted
            .iter()
            .filter(|item| item.layer.contract_hash != required.contract_hash)
            .copied()
            .collect::<Vec<_>>();
        if !stale.is_empty() {
            stale_contract.push(WarpProjectionIssue {
                slice_id: required.slice_id.clone(),
                reason: format!(
                    "accepted layer contract does not match required '{}'",
                    required.contract_hash
                ),
                evidence: stale.iter().map(|item| item.path.clone()).collect(),
            });
        }
        let current = accepted
            .iter()
            .filter(|item| item.layer.contract_hash == required.contract_hash)
            .copied()
            .collect::<Vec<_>>();
        let mut valid = Vec::new();
        for item in &current {
            let gates = crate::warp_refresh::query_gates(root, &manifest, required, &item.path, &item.layer, source);
            if !item.layer.result_hash.trim().is_empty() && gates.iter().all(|gate| gate.satisfied) {
                valid.push(*item);
            }
            gate_evidence.extend(gates);
        }
        let invalid_gates = gate_evidence
            .iter()
            .filter(|g| g.slice_id == required.slice_id && !g.satisfied)
            .map(|g| format!("{}={}", g.gate, g.status))
            .collect::<Vec<_>>();
        let result_hashes = valid
            .iter()
            .map(|item| item.layer.result_hash.clone())
            .collect::<BTreeSet<_>>();
        if result_hashes.len() > 1 {
            conflicts.push(WarpProjectionIssue {
                slice_id: required.slice_id.clone(),
                reason: format!(
                    "accepted layers disagree on result hashes: {}",
                    result_hashes.into_iter().collect::<Vec<_>>().join(", ")
                ),
                evidence: valid.iter().map(|item| item.path.clone()).collect(),
            });
        } else if stale.is_empty() && result_hashes.len() == 1 && invalid_gates.is_empty() {
            candidates.insert(required.slice_id.clone());
        } else if current.len() > valid.len() || !invalid_gates.is_empty() {
            let missing = required
                .evidence_gates
                .iter()
                .filter(|gate| {
                    !current.iter().any(|item| {
                        item.layer
                            .evidence
                            .get(*gate)
                            .is_some_and(|references| !references.is_empty())
                    })
                })
                .cloned()
                .collect::<Vec<_>>();
            blocked.push(WarpProjectionIssue {
                slice_id: required.slice_id.clone(),
                reason: if !invalid_gates.is_empty() {
                    format!("unresolved evidence gates: {}", invalid_gates.join(", "))
                } else if missing.is_empty() {
                    "accepted layer is missing a result hash or a complete evidence set".to_string()
                } else {
                    format!(
                        "accepted layer is missing evidence gates: {}",
                        missing.join(", ")
                    )
                },
                evidence: current.iter().map(|item| item.path.clone()).collect(),
            });
        } else if accepted.is_empty() {
            blocked.push(WarpProjectionIssue {
                slice_id: required.slice_id.clone(),
                reason: located
                    .iter()
                    .filter_map(|item| item.layer.reason.clone())
                    .next()
                    .unwrap_or_else(|| "no accepted completion layer is available".to_string()),
                evidence: located.iter().map(|item| item.path.clone()).collect(),
            });
        }
    }

    loop {
        let dependency_blocked = map
            .required_slices
            .iter()
            .filter(|required| candidates.contains(&required.slice_id))
            .filter_map(|required| {
                let missing = required
                    .depends_on
                    .iter()
                    .filter(|dependency| !candidates.contains(*dependency))
                    .cloned()
                    .collect::<Vec<_>>();
                (!missing.is_empty()).then(|| (required.slice_id.clone(), missing))
            })
            .collect::<Vec<_>>();
        if dependency_blocked.is_empty() {
            break;
        }
        for (slice_id, missing) in dependency_blocked {
            candidates.remove(&slice_id);
            blocked.push(WarpProjectionIssue {
                slice_id,
                reason: format!(
                    "required dependencies are not covered: {}",
                    missing.join(", ")
                ),
                evidence: Vec::new(),
            });
        }
    }

    let covered = candidates.into_iter().collect::<Vec<_>>();
    pending.sort();
    blocked.sort_by(|left, right| left.slice_id.cmp(&right.slice_id));
    stale_contract.sort_by(|left, right| left.slice_id.cmp(&right.slice_id));
    conflicts.sort_by(|left, right| left.slice_id.cmp(&right.slice_id));
    let state = if !conflicts.is_empty() || !stale_contract.is_empty() {
        "exploded"
    } else if !blocked.is_empty() {
        "blocked"
    } else if covered.len() == map.required_slices.len() && pending.is_empty() {
        "complete"
    } else {
        "incomplete"
    };
    let counts = BTreeMap::from([
        ("required".to_string(), map.required_slices.len()),
        ("covered".to_string(), covered.len()),
        ("pending".to_string(), pending.len()),
        ("blocked".to_string(), blocked.len()),
        ("stale_contract".to_string(), stale_contract.len()),
        ("conflicting".to_string(), conflicts.len()),
    ]);
    layer_ids.sort();
    WarpMergeOutput {
        evidence_status: crate::warp_evidence::combined_status(
            gate_evidence.iter().map(|g| g.status.as_str()),
        )
        .into(),
        contract_status: if state != "complete" {
            "unresolved"
        } else if map
            .required_slices
            .iter()
            .all(|s| s.evidence_mode == "checked" && !s.evidence_gates.is_empty())
        {
            "checked-gates-satisfied"
        } else {
            "declared-gates-satisfied"
        }
        .into(),
        gate_evidence,
        schema: MERGE_SCHEMA,
        warp_id: map.warp_id,
        bubble_uuid: map.bubble_uuid,
        root: root.display().to_string(),
        manifest,
        state: state.to_string(),
        counts,
        covered,
        pending,
        blocked,
        stale_contract,
        conflicts,
        layers: layer_ids,
    }
}

fn status(root: &Path, raw_lane: &str) -> anyhow::Result<WarpStatusOutput> {
    let lane = raw_lane.trim();
    if lane.is_empty() {
        anyhow::bail!("lane must not be blank");
    }
    let policy = load_suffix_policy(root)?;
    let mut files = collect_lane_files(root, lane, &policy)?;
    let bubble = match load_bubble_map(root, lane)? {
        Some((manifest, map)) => Some(compose_bubble_scoped(
            root,
            root,
            manifest,
            map,
            load_warp_layers(root, lane)?,
            &mut SourceFingerprints::default(),
        )?),
        None => None,
    };
    let ring = merge_ring(root, lane)?;
    if files.is_empty() && bubble.is_none() && ring.is_none() {
        let exclusions = recursive_exclusions(root, false)?;
        let mut nearby = WalkDir::new(root)
            .into_iter()
            .filter_entry(|entry| crate::warp_discovery::keep_entry(entry, &exclusions))
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_file())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(&format!("{lane}."))
            })
            .map(|entry| normalize_path(entry.path().strip_prefix(root).unwrap_or(entry.path())))
            .collect::<Vec<_>>();
        nearby.sort();
        let detail = if nearby.is_empty() {
            "no matching lane artifacts; check the lane identity and --dir (other roots were not searched)".to_string()
        } else {
            format!("nearby files have unsupported state suffixes: {}; recognized suffixes: {}; inspect `recur warp config` and select a configured suffix; check destination conflicts before any rename (no files changed)",
                nearby.join(", "), policy.active.iter().chain(&policy.complete).chain(&policy.interesting).chain(&policy.blocked).cloned().collect::<Vec<_>>().join(", "))
        };
        anyhow::bail!(
            "no eventness files found for lane '{}' in '{}': {}",
            lane,
            root.display(),
            detail
        );
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));

    let mut state_suffixes = BTreeMap::new();
    let mut state_groups = BTreeMap::from([
        ("active".to_string(), 0),
        ("complete".to_string(), 0),
        ("interesting".to_string(), 0),
        ("blocked".to_string(), 0),
        ("other".to_string(), 0),
    ]);
    let mut roles = TraceIdRoles {
        define: 0,
        consume: 0,
        produce: 0,
        trigger: 0,
    };
    let mut blocked_evidence = Vec::new();
    let mut gate_evidence = Vec::new();

    for file in &files {
        *state_suffixes.entry(file.state.clone()).or_insert(0) += 1;
        let group = group_for_state(&file.state, &policy);
        *state_groups.entry(group.to_string()).or_insert(0) += 1;
        let absolute = root.join(&file.path);
        let text = fs::read_to_string(&absolute)
            .with_context(|| format!("failed to read '{}'", absolute.display()))?;
        count_roles(&text, &mut roles);
        for line in text
            .lines()
            .filter_map(|l| l.strip_prefix("warp.receipt = "))
        {
            let receipt: serde_json::Value =
                serde_json::from_str(line).context("invalid lifecycle receipt metadata")?;
            let declared: WarpRequiredSlice = serde_json::from_value(receipt.clone())
                .context("invalid lifecycle receipt contract")?;
            let evidence: BTreeMap<String, Vec<String>> = serde_json::from_value(
                receipt
                    .get("evidence")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({})),
            )?;
            gate_evidence.extend(crate::warp_evidence::gates(root, &declared, &evidence));
        }
        if file_contains_blocker(&text) {
            *state_groups.entry("blocked".to_string()).or_insert(0) += 1;
            blocked_evidence.push(file.path.clone());
        }
    }

    let complete = state_groups["complete"];
    let interesting = state_groups["interesting"];
    let blocked = state_groups["blocked"];
    let mut signals = Vec::new();
    if complete > 0 {
        signals.push(WarpSignal {
            name: "complete-state-present".to_string(),
            weight: -1.0,
            evidence: files
                .iter()
                .filter(|file| group_for_state(&file.state, &policy) == "complete")
                .map(|file| file.path.clone())
                .collect(),
        });
    }
    if roles.define + roles.consume + roles.produce + roles.trigger > 0 {
        signals.push(WarpSignal {
            name: "trace-id-roles-present".to_string(),
            weight: -0.5,
            evidence: files.iter().map(|file| file.path.clone()).collect(),
        });
    }

    let mut residuals = Vec::new();
    let mut actions = Vec::new();
    for gate in gate_evidence.iter().filter(|g| !g.satisfied) {
        residuals.push(WarpResidual {
            name: format!(
                "evidence-gate:{}:{}:{}",
                gate.slice_id, gate.gate, gate.status
            ),
            weight: 5.0,
            evidence: gate.evidence.iter().map(|e| e.reference.clone()).collect(),
            blocker: true,
        });
    }
    if let Some(b) = &bubble {
        gate_evidence.extend(b.gate_evidence.clone());
    }
    if blocked > 0 {
        residuals.push(WarpResidual {
            name: "external-blocker".to_string(),
            weight: 5.0,
            evidence: blocked_evidence,
            blocker: true,
        });
        actions.push(WarpNextAction {
            kind: "await-approval".to_string(),
            lane: lane.to_string(),
            reason: "a blocker marker requires an external operator or event".to_string(),
        });
    } else {
        if complete == 0 && bubble.is_none() {
            residuals.push(WarpResidual {
                name: "missing-verification".to_string(),
                weight: 1.0,
                evidence: Vec::new(),
                blocker: false,
            });
        }
        if interesting > 0 {
            residuals.push(WarpResidual {
                name: "unresolved-interest".to_string(),
                weight: 1.0,
                evidence: files
                    .iter()
                    .filter(|file| group_for_state(&file.state, &policy) == "interesting")
                    .map(|file| file.path.clone())
                    .collect(),
                blocker: false,
            });
        }
        if !residuals.is_empty() {
            actions.push(WarpNextAction {
                kind: "verify".to_string(),
                lane: lane.to_string(),
                reason: "record verification or resolve the remaining eventness pressure"
                    .to_string(),
            });
        }
    }
    if ring.is_none() {
        if let Some(projection) = &bubble {
            add_projection_pressure(
                projection.state.as_str(),
                projection.pending.len(),
                &projection.layers,
                lane,
                &mut signals,
                &mut residuals,
                &mut actions,
            );
        }
    }
    if let Some(projection) = &ring {
        add_projection_pressure(
            projection.state.as_str(),
            projection.counts["pending"],
            std::slice::from_ref(&projection.manifest),
            lane,
            &mut signals,
            &mut residuals,
            &mut actions,
        );
    }
    let objective = residuals.iter().map(|residual| residual.weight).sum();
    let verdict = if residuals.iter().any(|residual| residual.blocker) {
        "blocked"
    } else if residuals.is_empty() {
        "optimum"
    } else {
        "sub_optimum"
    };

    Ok(WarpStatusOutput {
        recorded_state: if complete > 0 {
            "completion-present"
        } else {
            "no-completion-record"
        }
        .into(),
        evidence_status: crate::warp_evidence::combined_status(
            gate_evidence.iter().map(|g| g.status.as_str()),
        )
        .into(),
        contract_status: match bubble.as_ref() {
            Some(b) => b.contract_status.as_str(),
            None if gate_evidence.is_empty() => "not-declared",
            None if gate_evidence.iter().any(|g| !g.satisfied) => "unresolved",
            None => "declared-gates-satisfied",
        }
        .into(),
        gate_evidence,
        verdict_scope: "recorded-eventness-and-declared-coverage; does not certify test success",
        schema: SCHEMA,
        lane: lane.to_string(),
        scope: format!("{lane}.**"),
        root: root.display().to_string(),
        verdict: verdict.to_string(),
        objective,
        files,
        state_suffixes,
        state_groups,
        trace_id_roles: roles,
        signals,
        residuals,
        next_actions: actions,
        bubble,
        ring,
    })
}

fn add_projection_pressure(
    state: &str,
    pending: usize,
    evidence: &[String],
    lane: &str,
    signals: &mut Vec<WarpSignal>,
    residuals: &mut Vec<WarpResidual>,
    actions: &mut Vec<WarpNextAction>,
) {
    match state {
        "complete" => signals.push(WarpSignal {
            name: "warp-bubble-complete".to_string(),
            weight: -1.0,
            evidence: evidence.to_vec(),
        }),
        "exploded" => {
            residuals.push(WarpResidual {
                name: "warp-bubble-exploded".to_string(),
                weight: 5.0,
                evidence: evidence.to_vec(),
                blocker: true,
            });
            actions.push(WarpNextAction {
                kind: "evolve-warp".to_string(),
                lane: lane.to_string(),
                reason: "the composed bubble contains stale or conflicting accepted layers"
                    .to_string(),
            });
        }
        "blocked" => {
            residuals.push(WarpResidual {
                name: "warp-bubble-blocked".to_string(),
                weight: 5.0,
                evidence: evidence.to_vec(),
                blocker: true,
            });
            actions.push(WarpNextAction {
                kind: "resolve-slice-blocker".to_string(),
                lane: lane.to_string(),
                reason: "one or more required Slices cannot contribute accepted coverage"
                    .to_string(),
            });
        }
        _ => {
            residuals.push(WarpResidual {
                name: "incomplete-warp-coverage".to_string(),
                weight: 1.0,
                evidence: evidence.to_vec(),
                blocker: false,
            });
            actions.push(WarpNextAction {
                kind: "complete-slice".to_string(),
                lane: lane.to_string(),
                reason: format!("{} required Slice layer(s) remain pending", pending),
            });
        }
    }
}

fn load_suffix_policy(root: &Path) -> anyhow::Result<SuffixPolicy> {
    SuffixPolicy::load(root)
}

fn collect_lane_files(
    root: &Path,
    lane: &str,
    policy: &SuffixPolicy,
) -> anyhow::Result<Vec<WarpFile>> {
    let mut files = Vec::new();
    let exclusions = recursive_exclusions(root, false)?;
    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|entry| crate::warp_discovery::keep_entry(entry, &exclusions))
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(state) = state_from_name(name, policy) else {
            continue;
        };
        let stem = name.strip_suffix(".md").unwrap_or(name);
        if !stem.starts_with(&format!("{lane}.")) {
            continue;
        }
        let relative = path.strip_prefix(root).unwrap_or(path);
        let age_days = fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| SystemTime::now().duration_since(modified).ok())
            .map(|age| age.as_secs() / 86_400)
            .unwrap_or(0);
        files.push(WarpFile {
            path: normalize_path(relative),
            state,
            age_days,
        });
    }
    Ok(files)
}

fn recursive_exclusions(root: &Path, local: bool) -> anyhow::Result<Vec<String>> {
    if local {
        return Ok(Vec::new());
    }
    let mut exclusions = crate::warp_discovery::load_recursive_exclusions(root)?;
    exclusions.push(".recur".into());
    Ok(exclusions)
}

fn state_from_name(name: &str, policy: &SuffixPolicy) -> Option<String> {
    policy.state(name)
}

fn group_for_state(state: &str, policy: &SuffixPolicy) -> &'static str {
    policy.group(state)
}

fn count_roles(text: &str, roles: &mut TraceIdRoles) {
    for line in text.lines().map(str::to_ascii_lowercase) {
        if line.contains("define") {
            roles.define += 1;
        }
        if line.contains("publish") || line.contains("produce") {
            roles.produce += 1;
        }
        if line.contains("subscribe") || line.contains("consume") {
            roles.consume += 1;
        }
        if line.contains("trigger") {
            roles.trigger += 1;
        }
    }
}

fn file_contains_blocker(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("blocker") || lower.contains("operator approval")
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn emit_evidence_qualification(output: &WarpStatusOutput) {
    println!("  recorded state: {}", output.recorded_state);
    println!("  evidence status: {}", output.evidence_status);
    println!("  contract status: {}", output.contract_status);
    println!("  verdict scope: {}", output.verdict_scope);
}

fn emit(output: &WarpStatusOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp status for {}", output.lane);
    emit_evidence_qualification(output);
    println!("  verdict: {}", output.verdict);
    println!("  objective: {}", output.objective);
    println!("  files: {}", output.files.len());
    if output.residuals.is_empty() {
        println!("  residuals: none");
    } else {
        println!("  residuals:");
        for residual in &output.residuals {
            println!("    - {} ({})", residual.name, residual.weight);
        }
    }
    Ok(())
}

fn emit_explain(output: &WarpStatusOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp explanation for {}", output.lane);
    emit_evidence_qualification(output);
    println!("  verdict: {}", output.verdict);
    println!("  objective: {}", output.objective);
    println!("  evidence:");
    for signal in &output.signals {
        println!("    + {} ({})", signal.name, signal.weight);
        for path in &signal.evidence {
            println!("      - {}", path);
        }
    }
    if output.residuals.is_empty() {
        println!("  residuals: none");
    } else {
        println!("  residuals:");
        for residual in &output.residuals {
            println!("    - {} ({})", residual.name, residual.weight);
            for path in &residual.evidence {
                println!("      - {}", path);
            }
        }
    }
    Ok(())
}

fn emit_next(output: &WarpStatusOutput, json: bool) -> anyhow::Result<()> {
    let next = WarpNextOutput {
        schema: "warp-next-v1",
        lane: output.lane.clone(),
        verdict: output.verdict.clone(),
        objective: output.objective,
        next_actions: output
            .next_actions
            .iter()
            .map(|action| WarpNextAction {
                kind: action.kind.clone(),
                lane: action.lane.clone(),
                reason: action.reason.clone(),
            })
            .collect(),
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&next)?);
        return Ok(());
    }
    println!("Warp next for {}", next.lane);
    if next.next_actions.is_empty() {
        println!("  no action suggested");
    } else {
        for action in &next.next_actions {
            println!("  - {}: {}", action.kind, action.reason);
        }
    }
    Ok(())
}

fn emit_collapse_plan(output: &WarpCollapsePlanOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp collapse plan for {}", output.lane);
    println!("  verdict: {}", output.verdict);
    println!("  collapse known: {}", output.collapse_known.len());
    println!(
        "  preserve interesting: {}",
        output.preserve_interesting.len()
    );
    println!("  blockers: {}", output.blockers.len());
    println!("  ambiguous: {}", output.ambiguous.len());
    Ok(())
}

fn emit_config(output: &WarpConfigOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp config for {}", output.root);
    println!("  active: {}", output.active_suffixes.join(", "));
    println!("  complete: {}", output.complete_suffixes.join(", "));
    println!("  interesting: {}", output.interesting_suffixes.join(", "));
    println!("  blocked: {}", output.blocked_suffixes.join(", "));
    println!("  policy source: {}", output.policy_source);
    println!(
        "  removal policy: {}",
        serde_json::to_string(&output.removal)?
    );
    println!("  removal guards enforced: false (configuration only; no removal command)");
    println!(
        "  field sources: {}",
        serde_json::to_string(&output.field_sources)?
    );
    Ok(())
}

fn emit_map(output: &WarpMapOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp bubble map for {}", output.warp_id);
    println!("  manifest: {}", output.manifest);
    println!("  required slices: {}", output.required_slices.len());
    for required in &output.required_slices {
        println!("  - {} [{}]", required.slice_id, required.contract_hash);
    }
    Ok(())
}

fn emit_ring_map(output: &WarpRingMapOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp ring map for {}", output.warp_id);
    println!("  manifest: {}", output.manifest);
    println!("  coordinator: {}", output.coordinator_domain);
    println!("  projection depth: {}", output.projection_depth);
    println!("  domains: {}", output.domains.len());
    println!("  subscriptions: {}", output.subscriptions.len());
    Ok(())
}

fn emit_merge(output: &WarpMergeOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp bubble merge for {}", output.warp_id);
    println!("  evidence status: {}", output.evidence_status);
    println!("  contract status: {}", output.contract_status);
    for gate in &output.gate_evidence {
        println!(
            "  gate {}.{}: {} (satisfied={})",
            gate.slice_id, gate.gate, gate.status, gate.satisfied
        );
    }
    println!("  state: {}", output.state);
    println!(
        "  coverage: {}/{}",
        output.counts["covered"], output.counts["required"]
    );
    println!("  pending: {}", output.counts["pending"]);
    println!("  blocked: {}", output.counts["blocked"]);
    println!("  stale contracts: {}", output.counts["stale_contract"]);
    println!("  conflicts: {}", output.counts["conflicting"]);
    Ok(())
}

fn emit_ring_merge(output: &WarpRingMergeOutput, json: bool) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(output)?);
        return Ok(());
    }
    println!("Warp ring merge for {}", output.warp_id);
    println!("  state: {}", output.state);
    println!(
        "  domains ready: {}/{}",
        output.counts["ready"], output.counts["domains"]
    );
    println!("  subscriptions: {}", output.counts["subscriptions"]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    fn required(slice_id: &str, depends_on: &[&str]) -> WarpRequiredSlice {
        WarpRequiredSlice {
            intelligence_tick: None,
            slice_uuid: None,
            evidence_mode: "declared".into(),
            gate_rules: BTreeMap::new(),
            slice_id: slice_id.to_string(),
            contract_hash: format!("contract-{slice_id}"),
            depends_on: depends_on.iter().map(|value| value.to_string()).collect(),
            evidence_gates: vec!["tests".to_string()],
        }
    }

    fn located(slice_id: &str, attempt_id: &str, result_hash: &str) -> LocatedWarpLayer {
        LocatedWarpLayer {
            path: format!("{slice_id}.{attempt_id}.warp-layer.json"),
            layer: WarpSliceLayer {
                schema: SLICE_LAYER_SCHEMA.to_string(),
                warp_id: "demo.release".to_string(),
                slice_id: slice_id.to_string(),
                contract_hash: format!("contract-{slice_id}"),
                attempt_id: attempt_id.to_string(),
                result_state: "accepted".to_string(),
                result_hash: result_hash.to_string(),
                evidence: BTreeMap::from([(
                    "tests".to_string(),
                    vec![format!("receipt-{slice_id}")],
                )]),
                reason: None,
            },
        }
    }

    fn map() -> WarpBubbleMap {
        WarpBubbleMap {
            bubble_uuid: None,
            schema: BUBBLE_MAP_SCHEMA.to_string(),
            warp_id: "demo.release".to_string(),
            required_slices: vec![required("alpha", &[]), required("beta", &["alpha"])],
        }
    }

    fn write_json(path: &Path, value: serde_json::Value) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(
            path,
            format!("{}\n", serde_json::to_string_pretty(&value).unwrap()),
        )
        .unwrap();
    }

    fn write_complete_child(root: &Path, warp: &str) {
        write_json(
            &root.join(format!("{warp}.warp-map.json")),
            json!({
                "schema": BUBBLE_MAP_SCHEMA,
                "warp_id": warp,
                "required_slices": [{
                    "slice_id": "work",
                    "contract_hash": "work-v1",
                    "evidence_gates": ["tests"]
                }]
            }),
        );
        write_json(
            &root.join(format!("{warp}.work.attempt-1.warp-layer.json")),
            json!({
                "schema": SLICE_LAYER_SCHEMA,
                "warp_id": warp,
                "slice_id": "work",
                "contract_hash": "work-v1",
                "attempt_id": "attempt-1",
                "result_state": "accepted",
                "result_hash": "result-v1",
                "evidence": {"tests": ["receipt.json"]}
            }),
        );
    }

    #[test]
    fn descendant_layers_are_separate_from_parent_progress() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        write_complete_child(root, "demo.parent");
        write_complete_child(root, "demo.parent.split");
        write_complete_child(root, "demo.parent.split.computer");
        for local in [false, true] {
            let parent = load_warp_layers_scoped(root, "demo.parent", local).unwrap();
            assert_eq!(parent.len(), 1);
            assert_eq!(parent[0].layer.warp_id, "demo.parent");
            let child = load_warp_layers_scoped(root, "demo.parent.split", local).unwrap();
            assert_eq!(child.len(), 1);
            assert_eq!(child[0].layer.warp_id, "demo.parent.split");
        }
        assert_eq!(merge_bubble(root, "demo.parent").unwrap().state, "complete");
        assert_eq!(
            merge_bubble(root, "demo.parent.split").unwrap().state,
            "complete"
        );
    }

    #[test]
    fn descendant_exclusion_requires_valid_exact_sibling_declaration() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        write_complete_child(root, "demo.parent");
        write_complete_child(root, "demo.parent.split");
        let declaration = root.join("demo.parent.split.warp-map.json");
        let valid = fs::read(&declaration).unwrap();
        for invalid in [
            json!({}),
            json!({"schema": BUBBLE_MAP_SCHEMA, "warp_id": "demo.other", "required_slices": [{"slice_id":"work","contract_hash":"v1"}]}),
            json!({"schema": BUBBLE_MAP_SCHEMA, "warp_id": "demo.parent.split", "required_slices": []}),
        ] {
            write_json(&declaration, invalid);
            assert!(load_warp_layers(root, "demo.parent").is_err());
        }
        fs::remove_file(&declaration).unwrap();
        assert!(load_warp_layers(root, "demo.parent").is_err());
        fs::create_dir(root.join("elsewhere")).unwrap();
        fs::write(root.join("elsewhere/demo.parent.split.warp-map.json"), &valid).unwrap();
        assert!(load_warp_layers(root, "demo.parent").is_err());
        fs::write(&declaration, valid).unwrap();
        assert!(load_warp_layers(root, "demo.parent").is_ok());
    }

    #[test]
    fn descendant_declaration_does_not_hide_wrong_filename_identity() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        write_complete_child(root, "demo.parent");
        write_complete_child(root, "demo.parent.split");
        let parent_layer = root.join("demo.parent.work.attempt-1.warp-layer.json");
        let original = fs::read(&parent_layer).unwrap();
        let mut corrupt: serde_json::Value = serde_json::from_slice(&original).unwrap();
        for wrong_owner in ["demo.parent.split", "demo.other"] {
            corrupt["warp_id"] = json!(wrong_owner);
            write_json(&parent_layer, corrupt.clone());
            assert!(load_warp_layers(root, "demo.parent").is_err());
        }
        fs::write(parent_layer, original).unwrap();
        let child_layer = root.join("demo.parent.split.work.attempt-1.warp-layer.json");
        let mut corrupt: serde_json::Value =
            serde_json::from_slice(&fs::read(&child_layer).unwrap()).unwrap();
        corrupt["attempt_id"] = json!("");
        write_json(&child_layer, corrupt.clone());
        assert!(load_warp_layers(root, "demo.parent").is_err());
        corrupt["attempt_id"] = json!("attempt-1");
        corrupt["schema"] = json!("invalid");
        write_json(&child_layer, corrupt);
        assert!(load_warp_layers(root, "demo.parent").is_err());
    }

    fn write_ring(root: &Path, warp: &str, child_warp: &str, relative_root: &str, depth: usize) {
        write_json(
            &root.join(format!("{warp}.warp-ring.json")),
            json!({
                "schema": "warp-ring-map-v1",
                "warp_id": warp,
                "coordinator_domain": "coordinator",
                "projection_depth": depth,
                "domains": [
                    {
                        "domain_id": "coordinator",
                        "relative_root": ".",
                        "role": "coordinator",
                        "warp_id": warp
                    },
                    {
                        "domain_id": "worker",
                        "relative_root": relative_root,
                        "role": "worker",
                        "warp_id": child_warp,
                        "required_state": "complete"
                    }
                ],
                "subscriptions": []
            }),
        );
    }

    fn write_parent_acceptance(root: &Path, result_hash: &str) {
        write_json(
            &root.join("coordinator.release.warp-map.json"),
            json!({
                "schema": BUBBLE_MAP_SCHEMA,
                "warp_id": "coordinator.release",
                "required_slices": [{
                    "slice_id": "accept-worker",
                    "contract_hash": "accept-worker-v1",
                    "evidence_gates": ["integration"]
                }]
            }),
        );
        write_json(
            &root.join("coordinator.release.accept-worker.attempt-1.warp-layer.json"),
            json!({
                "schema": SLICE_LAYER_SCHEMA,
                "warp_id": "coordinator.release",
                "slice_id": "accept-worker",
                "contract_hash": "accept-worker-v1",
                "attempt_id": "attempt-1",
                "result_state": "accepted",
                "result_hash": result_hash,
                "evidence": {"integration": ["receipt.json"]}
            }),
        );
    }

    fn write_accepted_ring(root: &Path, subscriptions: serde_json::Value) {
        write_json(
            &root.join("coordinator.release.warp-ring.json"),
            json!({
                "schema": "warp-ring-map-v1",
                "warp_id": "coordinator.release",
                "coordinator_domain": "coordinator",
                "projection_depth": 2,
                "domains": [
                    {
                        "domain_id": "coordinator",
                        "relative_root": ".",
                        "role": "coordinator",
                        "warp_id": "coordinator.release"
                    },
                    {
                        "domain_id": "worker",
                        "relative_root": "worker",
                        "role": "worker",
                        "warp_id": "worker.release",
                        "public_contract_hash": "worker-public-v1",
                        "required_state": "complete",
                        "parent_acceptance": {
                            "slice_id": "accept-worker",
                            "contract_hash": "accept-worker-v1"
                        }
                    }
                ],
                "subscriptions": subscriptions
            }),
        );
    }

    #[test]
    fn bubble_merge_is_completion_order_independent_and_idempotent() {
        let alpha = located("alpha", "attempt-a", "result-a");
        let beta = located("beta", "attempt-b", "result-b");
        let forward = compose_bubble(
            Path::new("fixture"),
            "demo.release.warp-map.json".to_string(),
            map(),
            vec![alpha.clone(), beta.clone()],
            &mut SourceFingerprints::default(),
        );
        let reverse_with_retry = compose_bubble(
            Path::new("fixture"),
            "demo.release.warp-map.json".to_string(),
            map(),
            vec![beta, alpha.clone(), alpha],
            &mut SourceFingerprints::default(),
        );

        assert_eq!(forward.state, "complete");
        assert_eq!(
            serde_json::to_value(&forward).unwrap(),
            serde_json::to_value(&reverse_with_retry).unwrap()
        );
    }

    #[test]
    fn incompatible_accepted_results_explode_the_bubble() {
        let output = compose_bubble(
            Path::new("fixture"),
            "demo.release.warp-map.json".to_string(),
            WarpBubbleMap {
                bubble_uuid: None,
                schema: BUBBLE_MAP_SCHEMA.to_string(),
                warp_id: "demo.release".to_string(),
                required_slices: vec![required("alpha", &[])],
            },
            vec![
                located("alpha", "attempt-a", "result-one"),
                located("alpha", "attempt-b", "result-two"),
            ],
            &mut SourceFingerprints::default(),
        );

        assert_eq!(output.state, "exploded");
        assert!(output.covered.is_empty());
        assert_eq!(output.conflicts.len(), 1);
    }

    #[test]
    fn dependency_cycles_are_rejected_before_composition() {
        let cyclic = WarpBubbleMap {
            bubble_uuid: None,
            schema: BUBBLE_MAP_SCHEMA.to_string(),
            warp_id: "demo.release".to_string(),
            required_slices: vec![required("alpha", &["beta"]), required("beta", &["alpha"])],
        };

        let error = validate_bubble_map(&cyclic, "demo.release", Path::new("map.json"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("dependency cycle"));
    }

    #[test]
    fn completed_child_without_parent_acceptance_is_blocked() {
        let temporary = tempdir().unwrap();
        let worker = temporary.path().join("worker");
        fs::create_dir_all(&worker).unwrap();
        write_complete_child(&worker, "worker.release");
        write_ring(
            temporary.path(),
            "coordinator.release",
            "worker.release",
            "worker",
            2,
        );

        let projection = merge_ring(temporary.path(), "coordinator.release")
            .unwrap()
            .unwrap();
        assert_eq!(projection.state, "blocked");
        let worker = projection
            .domains
            .iter()
            .find(|domain| domain.domain_id == "worker")
            .unwrap();
        assert_eq!(worker.state, "complete");
        assert_eq!(worker.parent_acceptance, "missing");
    }

    #[test]
    fn ring_rejects_domain_roots_outside_the_workspace() {
        let workspace = tempdir().unwrap();
        let outside = tempdir().unwrap();
        write_complete_child(outside.path(), "worker.release");
        let relative = outside.path().to_string_lossy().to_string();
        write_ring(
            workspace.path(),
            "coordinator.release",
            "worker.release",
            &relative,
            2,
        );

        let error = merge_ring(workspace.path(), "coordinator.release")
            .unwrap_err()
            .to_string();
        assert!(error.contains("escapes ring root"));
    }

    #[test]
    fn recursive_ring_cycles_are_rejected() {
        let temporary = tempdir().unwrap();
        write_ring(
            temporary.path(),
            "coordinator.release",
            "coordinator.release",
            ".",
            3,
        );

        let error = merge_ring(temporary.path(), "coordinator.release")
            .unwrap_err()
            .to_string();
        assert!(error.contains("cycle detected"));
    }

    #[test]
    fn recursive_ring_depth_is_bounded() {
        let temporary = tempdir().unwrap();
        let child = temporary.path().join("child");
        let grandchild = child.join("grandchild");
        fs::create_dir_all(&grandchild).unwrap();
        write_ring(
            temporary.path(),
            "coordinator.release",
            "child.release",
            "child",
            1,
        );
        write_ring(
            &child,
            "child.release",
            "grandchild.release",
            "grandchild",
            3,
        );
        write_complete_child(&grandchild, "grandchild.release");

        let error = merge_ring(temporary.path(), "coordinator.release")
            .unwrap_err()
            .to_string();
        assert!(error.contains("projection depth exhausted"));
    }

    #[test]
    fn stale_child_public_contract_explodes_parent_acceptance() {
        let temporary = tempdir().unwrap();
        let worker = temporary.path().join("worker");
        fs::create_dir_all(&worker).unwrap();
        write_complete_child(&worker, "worker.release");
        write_parent_acceptance(temporary.path(), "old-worker-public");
        write_accepted_ring(temporary.path(), json!([]));

        let projection = merge_ring(temporary.path(), "coordinator.release")
            .unwrap()
            .unwrap();
        assert_eq!(projection.state, "exploded");
        let worker = projection
            .domains
            .iter()
            .find(|domain| domain.domain_id == "worker")
            .unwrap();
        assert_eq!(worker.parent_acceptance, "stale-public-contract");
    }

    #[test]
    fn stale_subscription_blocks_otherwise_complete_ring() {
        let temporary = tempdir().unwrap();
        let worker = temporary.path().join("worker");
        fs::create_dir_all(&worker).unwrap();
        write_complete_child(&worker, "worker.release");
        write_parent_acceptance(temporary.path(), "worker-public-v1");
        write_accepted_ring(
            temporary.path(),
            json!([{
                "subscription_id": "worker-receipt",
                "direction": "child-to-parent",
                "source_domain": "worker",
                "target_domain": "coordinator",
                "filter": "receipt.worker.**",
                "event_contract": "recur-watch-event-v1",
                "freshness_seconds": 1
            }]),
        );
        fs::create_dir_all(temporary.path().join(".recur/watch")).unwrap();
        fs::write(
            temporary
                .path()
                .join(".recur/watch/recur-watch.worker-receipt.status.current.md"),
            "state = \"active\"\nack = \"accepted\"\nlast_event_at = \"unix:1\"\n",
        )
        .unwrap();

        let projection = merge_ring(temporary.path(), "coordinator.release")
            .unwrap()
            .unwrap();
        assert_eq!(projection.state, "blocked");
        assert_eq!(projection.subscriptions[0].state, "stale");
    }
}
