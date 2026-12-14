//! Project-local `.recur/config.toml` support.
//!
//! Phase 1 goal: make separator policy project-aware without rigid schemas.

use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

const RECUR_DIR: &str = ".recur";
const CONFIG_FILE: &str = "config.toml";
const CHECKPOINT_FILE: &str = "checkpoints.md";

pub const DEFAULT_REVEAL_MODE: &str = "single-thread";
pub const DEFAULT_REVEAL_ENTRY_SUFFIX: &str = ".recur.md";
pub const DEFAULT_REVEAL_TRUST: &str = "config-first";
pub const DEFAULT_REVEAL_MAX_THREADS: usize = 1;
pub const DEFAULT_REVEAL_SKIP_PERSONA_IF_KNOWN: bool = true;
pub const DEFAULT_REVEAL_ORDER_STEPS: &[&str] = &[
    "persona",
    "agent",
    "agenda",
    "goals.now",
    "schedule.next",
    "pull.first",
    "pull.then",
    "verify",
    "tool.escape",
    "do.not.disturb",
    "ready.state",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneConfig {
    pub name: String,
    pub dir: PathBuf,
    pub sep: char,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckpointConfig {
    pub file: Option<PathBuf>,
    pub root_pattern: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusConfig {
    pub current_suffix: Option<String>,
    pub todo_suffix: Option<String>,
    pub complete_suffix: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraversalConfig {
    pub max_depth: Option<usize>,
    pub depth_guard: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevealOrderConfig {
    pub steps: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevealMergeConfig {
    pub default_role: Option<String>,
    pub default_handoff: Option<String>,
    pub default_touch: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevealRankConfig {
    pub prefer_current: Option<bool>,
    pub prefer_trigger_event: Option<bool>,
    pub prefer_recurring: Option<bool>,
    pub prefer_complete: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevealConfig {
    pub types: crate::reveal_artifact::TypePolicy,
    pub mode: Option<String>,
    pub entry_suffix: Option<String>,
    pub trust: Option<String>,
    pub max_threads: Option<usize>,
    pub skip_persona_if_known: Option<bool>,
    pub order: Option<RevealOrderConfig>,
    pub merge: Option<RevealMergeConfig>,
    pub rank: Option<RevealRankConfig>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitPlaceholderConfig {
    pub enabled: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitContentSearchConfig {
    pub enabled: Option<bool>,
    pub max_file_bytes: Option<usize>,
    pub skip_binary_files: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitStdinConfig {
    pub enabled: Option<bool>,
    pub exclude_missing: Option<bool>,
    pub resolve_relative_to_root: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitTraversalBudgetConfig {
    pub enabled: Option<bool>,
    pub max_depth: Option<usize>,
    pub depth_guard: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitTraceIdConfig {
    pub enabled: Option<bool>,
    pub producer_keywords: Option<String>,
    pub consumer_keywords: Option<String>,
    pub trigger_keywords: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraitsConfig {
    pub content_search: Option<TraitContentSearchConfig>,
    pub separator_merge: Option<TraitPlaceholderConfig>,
    pub stdin: Option<TraitStdinConfig>,
    pub traversal_budget: Option<TraitTraversalBudgetConfig>,
    pub trace_id: Option<TraitTraceIdConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurConfig {
    pub project_root: PathBuf,
    pub config_path: PathBuf,
    pub lanes: Vec<LaneConfig>,
    pub checkpoint: Option<CheckpointConfig>,
    pub status: Option<StatusConfig>,
    pub traversal: Option<TraversalConfig>,
    pub reveal: Option<RevealConfig>,
    pub traits: Option<TraitsConfig>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SerializableLane {
    pub name: String,
    pub dir: String,
    pub sep: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InitResult {
    pub root: String,
    pub config_path: String,
    pub lanes: Vec<SerializableLane>,
    pub checkpoints_created: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SeparatorUpdate {
    pub name: String,
    pub dir: String,
    pub configured_sep: String,
    pub suggested_sep: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AnalyzeReport {
    pub root: String,
    pub config_found: bool,
    pub config_path: Option<String>,
    pub detected_lanes: Vec<SerializableLane>,
    pub additions: Vec<SerializableLane>,
    pub separator_updates: Vec<SeparatorUpdate>,
    pub missing_directories: Vec<String>,
}

impl LaneConfig {
    pub fn to_serializable(&self) -> SerializableLane {
        SerializableLane {
            name: self.name.clone(),
            dir: normalize_path_for_config(&self.dir),
            sep: self.sep.to_string(),
        }
    }
}

impl RecurConfig {
    fn from_toml(project_root: PathBuf, config_path: PathBuf, toml_text: &str) -> Result<Self> {
        let value: toml::Value = toml::from_str(toml_text)
            .with_context(|| format!("Failed to parse {}", config_path.display()))?;
        let table = value.as_table().with_context(|| {
            format!(
                "Top-level TOML must be a table in {}",
                config_path.display()
            )
        })?;

        let mut lanes = Vec::new();
        let mut checkpoint = None;
        let mut status = None;
        let mut traversal = None;
        let mut reveal = None;
        let mut traits = None;

        for (section, raw_value) in table {
            let Some(section_table) = raw_value.as_table() else {
                continue;
            };

            match section.as_str() {
                "recur-lang" => {} // Companion policy is never a file-discovery lane.
                "checkpoint" => {
                    checkpoint = Some(parse_checkpoint_section(section_table));
                }
                "status" => {
                    status = Some(parse_status_section(section_table));
                }
                "traversal" => {
                    traversal = Some(parse_traversal_section(section_table));
                }
                "reveal" => {
                    reveal = Some(parse_reveal_section(section_table)?);
                }
                "traits" => {
                    traits = Some(parse_traits_section(section_table));
                }
                _ => {
                    if let Some(lane) = parse_lane_section(section, section_table) {
                        lanes.push(lane);
                    }
                }
            }
        }

        sort_lanes(&mut lanes);

        Ok(Self {
            project_root,
            config_path,
            lanes,
            checkpoint,
            status,
            traversal,
            reveal,
            traits,
        })
    }

    pub fn separator_for_dir(&self, dir: &Path) -> Option<char> {
        let target = self.project_relative_components(dir);
        if target.is_empty() {
            return None;
        }

        let mut best_match: Option<(usize, char)> = None;

        for lane in &self.lanes {
            let lane_components = normalized_components(&lane.dir);
            if lane_components.is_empty() {
                continue;
            }

            if is_prefix(&lane_components, &target) {
                let depth = lane_components.len();
                match best_match {
                    Some((best_depth, _)) if best_depth >= depth => {}
                    _ => best_match = Some((depth, lane.sep)),
                }
            }
        }

        best_match.map(|(_, sep)| sep)
    }

    fn project_relative_components(&self, dir: &Path) -> Vec<String> {
        let relative = if dir.is_absolute() {
            dir.strip_prefix(&self.project_root)
                .unwrap_or(dir)
                .to_path_buf()
        } else {
            dir.to_path_buf()
        };
        normalized_components(&relative)
    }
}

// Check each component before reading TOML. A broken link or an inaccessible
// config is an error, never permission to initialize an ancestor instead.
fn checked_vault_file(project: &Path, filename: &str) -> Result<Option<PathBuf>> {
    let mut path = project.to_path_buf();
    for name in [RECUR_DIR, filename] {
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        }
        path = path.canonicalize()?;
        ensure!(
            path.starts_with(project),
            "Configuration escapes project root: {filename}"
        );
        if name == RECUR_DIR {
            ensure!(path.is_dir(), ".recur must be a directory");
        } else {
            ensure!(path.is_file(), "{filename} must be a regular file");
        }
    }
    Ok(Some(path))
}

fn checked_config(project: &Path) -> Result<Option<PathBuf>> {
    checked_vault_file(project, CONFIG_FILE)
}

pub(crate) fn select_config(root: &Path, local: bool) -> Result<(&Path, Option<PathBuf>)> {
    for project in root.ancestors() {
        let config = checked_config(project)?;
        if local || config.is_some() {
            return Ok((project, config));
        }
    }
    Ok((root, None))
}

/// Like load_nearest, but validate each path component before loading TOML.
pub fn load_checked_nearest(root: &Path) -> Result<Option<RecurConfig>> {
    let root = root.canonicalize()?;
    let (project, config) = select_config(&root, false)?;
    let Some(path) = config else {
        return Ok(None);
    };
    let text = fs::read_to_string(&path)?;
    RecurConfig::from_toml(project.to_path_buf(), path, &text).map(Some)
}

/// For companions reading policy sections without deserializing the entire project.
pub fn checked_config_path(start: &Path) -> Result<Option<PathBuf>> {
    let root = start.canonicalize()?;
    Ok(select_config(&root, false)?.1)
}

pub fn load_nearest(start: &Path) -> Result<Option<RecurConfig>> {
    let Some(root) = find_config_root(start) else {
        return Ok(None);
    };
    load_from_root(&root)
}

pub fn load_from_root(root: &Path) -> Result<Option<RecurConfig>> {
    let config_path = root.join(RECUR_DIR).join(CONFIG_FILE);
    if !config_path.exists() {
        return Ok(None);
    }

    let text = fs::read_to_string(&config_path)
        .with_context(|| format!("Failed to read {}", config_path.display()))?;
    let config = RecurConfig::from_toml(root.to_path_buf(), config_path, &text)?;
    Ok(Some(config))
}

// Both Reveal and core init publish a complete file in the target directory.
// Resolve local links first. Replacing a name never truncates a hard-link alias.
pub(crate) fn publish_config(
    project: &Path,
    destination: Option<&Path>,
    original: &[u8],
    updated: &[u8],
) -> Result<()> {
    let path = project.join(RECUR_DIR).join(CONFIG_FILE);
    let target = destination.unwrap_or(&path);
    let parent = target.parent().context("Invalid config path")?;
    if destination.is_none() {
        fs::create_dir_all(parent)?;
    }
    let unchanged = || -> Result<()> {
        ensure!(
            checked_config(project)?.as_deref() == destination,
            "Config changed during init"
        );
        Ok(())
    };
    unchanged()?;
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    staged.write_all(updated)?;
    staged.as_file().sync_all()?;
    unchanged()?;
    if destination.is_some() {
        let permissions = fs::metadata(target)?.permissions();
        ensure!(!permissions.readonly(), "Configuration is read-only");
        ensure!(fs::read(target)? == original, "Config changed during init");
        staged.as_file().set_permissions(permissions)?;
        staged.persist(target).map_err(|e| e.error)?;
    } else {
        staged.persist_noclobber(target).map_err(|e| e.error)?;
    }
    Ok(())
}

// defines: main.release.security_029.project_writes.init
pub fn init_project(root: &Path, force: bool) -> Result<InitResult> {
    let root = normalize_root(root);
    fs::create_dir_all(&root)?;
    let project = root.canonicalize()?;
    let recur_dir = project.join(RECUR_DIR);
    let config_path = root.join(RECUR_DIR).join(CONFIG_FILE);

    // Check both paths before changing either one. An unusable checkpoints
    // file must not leave a new or regenerated configuration behind.
    let destination = checked_config(&project)?;
    let checkpoints = checked_vault_file(&project, CHECKPOINT_FILE)?;
    ensure!(
        destination.is_none() || destination != checkpoints,
        "Configuration and checkpoints must use different files"
    );
    let lanes = if let Some(path) = destination.as_ref().filter(|_| !force) {
        let text = fs::read_to_string(path)?;
        let configured = RecurConfig::from_toml(project.clone(), path.clone(), &text)?;
        crate::reveal_profiles::init_at(&project, false, true)?;
        configured.lanes
    } else {
        let original = destination
            .as_ref()
            .map(fs::read)
            .transpose()?
            .unwrap_or_default();
        let lanes = discover_lanes(&root)?;
        let config_text = render_config_toml(&lanes);
        publish_config(
            &project,
            destination.as_deref(),
            &original,
            config_text.as_bytes(),
        )?;
        lanes
    };

    let checkpoints_created = checkpoints.is_none();
    if checkpoints_created {
        ensure!(
            checked_vault_file(&project, CHECKPOINT_FILE)?.is_none(),
            "Checkpoint destination changed during init"
        );
        let mut file = tempfile::NamedTempFile::new_in(&recur_dir)?;
        file.write_all(b"# recur checkpoints\n")?;
        file.persist_noclobber(recur_dir.join(CHECKPOINT_FILE))
            .map_err(|e| e.error)?;
    }

    Ok(InitResult {
        root: root.display().to_string(),
        config_path: config_path.display().to_string(),
        lanes: lanes.iter().map(LaneConfig::to_serializable).collect(),
        checkpoints_created,
    })
}

pub fn analyze_project(root: &Path) -> Result<AnalyzeReport> {
    let root = normalize_root(root);
    let detected = discover_lanes(&root)?;
    let detected_serializable: Vec<SerializableLane> =
        detected.iter().map(LaneConfig::to_serializable).collect();

    let loaded = checked_config(&root.canonicalize()?)?
        .map(|path| {
            let text = fs::read_to_string(path)?;
            RecurConfig::from_toml(root.clone(), root.join(RECUR_DIR).join(CONFIG_FILE), &text)
        })
        .transpose()?;
    let Some(config) = loaded else {
        return Ok(AnalyzeReport {
            root: root.display().to_string(),
            config_found: false,
            config_path: None,
            detected_lanes: detected_serializable.clone(),
            additions: detected_serializable,
            separator_updates: Vec::new(),
            missing_directories: Vec::new(),
        });
    };

    let mut configured_by_dir: BTreeMap<String, &LaneConfig> = BTreeMap::new();
    for lane in &config.lanes {
        configured_by_dir.insert(normalize_path_for_compare(&lane.dir), lane);
    }

    let mut additions = Vec::new();
    let mut separator_updates = Vec::new();
    for lane in &detected {
        let lane_key = normalize_path_for_compare(&lane.dir);
        match configured_by_dir.get(&lane_key) {
            Some(existing) if existing.sep != lane.sep => {
                separator_updates.push(SeparatorUpdate {
                    name: existing.name.clone(),
                    dir: normalize_path_for_config(&existing.dir),
                    configured_sep: existing.sep.to_string(),
                    suggested_sep: lane.sep.to_string(),
                });
            }
            None => additions.push(lane.to_serializable()),
            _ => {}
        }
    }

    let detected_dirs: HashSet<String> = detected
        .iter()
        .map(|lane| normalize_path_for_compare(&lane.dir))
        .collect();

    let mut missing_directories = Vec::new();
    for lane in &config.lanes {
        let key = normalize_path_for_compare(&lane.dir);
        if !detected_dirs.contains(&key) {
            let lane_path = root.join(&lane.dir);
            if !lane_path.exists() {
                missing_directories.push(normalize_path_for_config(&lane.dir));
            }
        }
    }

    Ok(AnalyzeReport {
        root: root.display().to_string(),
        config_found: true,
        config_path: Some(config.config_path.display().to_string()),
        detected_lanes: detected_serializable,
        additions,
        separator_updates,
        missing_directories,
    })
}

pub fn discover_lanes(root: &Path) -> Result<Vec<LaneConfig>> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    let preferred = ["src", "docs", "julia-tests", "tests", "test", "scripts"];
    for name in preferred {
        let path = root.join(name);
        if path.is_dir() {
            candidates.push(PathBuf::from(name));
        }
    }

    for entry in fs::read_dir(root).with_context(|| format!("Failed to read {}", root.display()))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let name = entry.file_name();
        let name = name.to_string_lossy();
        if should_skip_directory_name(&name) {
            continue;
        }

        let relative = PathBuf::from(name.as_ref());
        if candidates.iter().any(|p| p == &relative) {
            continue;
        }

        if contains_hierarchical_files(&entry.path()) {
            candidates.push(relative);
        }
    }

    let mut lanes = Vec::new();
    for dir in candidates {
        let abs = root.join(&dir);
        let sep = detect_separator(&abs);
        let name = normalize_lane_name(dir.file_name().and_then(|n| n.to_str()).unwrap_or("lane"));
        lanes.push(LaneConfig { name, dir, sep });
    }

    sort_lanes(&mut lanes);
    uniquify_lane_names(&mut lanes);
    Ok(lanes)
}

fn find_config_root(start: &Path) -> Option<PathBuf> {
    let mut current = if start.is_file() {
        start.parent()?.to_path_buf()
    } else {
        start.to_path_buf()
    };

    loop {
        let candidate = current.join(RECUR_DIR).join(CONFIG_FILE);
        if candidate.exists() {
            return Some(current);
        }

        let Some(parent) = current.parent() else {
            break;
        };
        current = parent.to_path_buf();
    }

    None
}

fn parse_lane_section(name: &str, table: &toml::value::Table) -> Option<LaneConfig> {
    let dir = table.get("dir")?.as_str()?;
    let sep = table.get("sep")?.as_str()?;
    let sep_char = sep.chars().next()?;
    if dir.trim().is_empty() {
        return None;
    }

    Some(LaneConfig {
        name: name.to_string(),
        dir: PathBuf::from(dir),
        sep: sep_char,
    })
}

fn parse_checkpoint_section(table: &toml::value::Table) -> CheckpointConfig {
    CheckpointConfig {
        file: table
            .get("file")
            .and_then(|v| v.as_str())
            .map(PathBuf::from),
        root_pattern: table
            .get("root_pattern")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_status_section(table: &toml::value::Table) -> StatusConfig {
    StatusConfig {
        current_suffix: table
            .get("current_suffix")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        todo_suffix: table
            .get("todo_suffix")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        complete_suffix: table
            .get("complete_suffix")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_traversal_section(table: &toml::value::Table) -> TraversalConfig {
    TraversalConfig {
        max_depth: table
            .get("max_depth")
            .and_then(|v| v.as_integer())
            .and_then(|v| usize::try_from(v).ok()),
        depth_guard: table
            .get("depth_guard")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_reveal_order_section(table: &toml::value::Table) -> RevealOrderConfig {
    RevealOrderConfig {
        steps: table
            .get("steps")
            .and_then(|v| v.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn parse_reveal_merge_section(table: &toml::value::Table) -> RevealMergeConfig {
    RevealMergeConfig {
        default_role: table
            .get("default_role")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        default_handoff: table
            .get("default_handoff")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        default_touch: table
            .get("default_touch")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_reveal_rank_section(table: &toml::value::Table) -> RevealRankConfig {
    RevealRankConfig {
        prefer_current: table.get("prefer_current").and_then(|v| v.as_bool()),
        prefer_trigger_event: table.get("prefer_trigger_event").and_then(|v| v.as_bool()),
        prefer_recurring: table.get("prefer_recurring").and_then(|v| v.as_bool()),
        prefer_complete: table.get("prefer_complete").and_then(|v| v.as_bool()),
    }
}

fn parse_reveal_section(table: &toml::value::Table) -> Result<RevealConfig> {
    crate::reveal_profiles::Profiles::parse(table)?;
    Ok(RevealConfig {
        types: table
            .get("types")
            .map(crate::reveal_artifact::TypePolicy::parse)
            .transpose()?
            .unwrap_or_default(),
        mode: table
            .get("mode")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        entry_suffix: table
            .get("entry_suffix")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        trust: table
            .get("trust")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        max_threads: table
            .get("max_threads")
            .and_then(|v| v.as_integer())
            .and_then(|v| usize::try_from(v).ok()),
        skip_persona_if_known: table.get("skip_persona_if_known").and_then(|v| v.as_bool()),
        order: table
            .get("order")
            .and_then(|v| v.as_table())
            .map(parse_reveal_order_section),
        merge: table
            .get("merge")
            .and_then(|v| v.as_table())
            .map(parse_reveal_merge_section),
        rank: table
            .get("rank")
            .and_then(|v| v.as_table())
            .map(parse_reveal_rank_section),
    })
}

fn parse_trait_placeholder_section(table: &toml::value::Table) -> TraitPlaceholderConfig {
    TraitPlaceholderConfig {
        enabled: table.get("enabled").and_then(|v| v.as_bool()),
        notes: table
            .get("notes")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_trait_content_search_section(table: &toml::value::Table) -> TraitContentSearchConfig {
    TraitContentSearchConfig {
        enabled: table.get("enabled").and_then(|v| v.as_bool()),
        max_file_bytes: table
            .get("max_file_bytes")
            .and_then(|v| v.as_integer())
            .and_then(|v| usize::try_from(v).ok()),
        skip_binary_files: table.get("skip_binary_files").and_then(|v| v.as_bool()),
        notes: table
            .get("notes")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_trait_traversal_budget_section(table: &toml::value::Table) -> TraitTraversalBudgetConfig {
    TraitTraversalBudgetConfig {
        enabled: table.get("enabled").and_then(|v| v.as_bool()),
        max_depth: table
            .get("max_depth")
            .and_then(|v| v.as_integer())
            .and_then(|v| usize::try_from(v).ok()),
        depth_guard: table
            .get("depth_guard")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        notes: table
            .get("notes")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_trait_trace_id_section(table: &toml::value::Table) -> TraitTraceIdConfig {
    TraitTraceIdConfig {
        enabled: table.get("enabled").and_then(|v| v.as_bool()),
        producer_keywords: table
            .get("producer_keywords")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        consumer_keywords: table
            .get("consumer_keywords")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        trigger_keywords: table
            .get("trigger_keywords")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        notes: table
            .get("notes")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_trait_stdin_section(table: &toml::value::Table) -> TraitStdinConfig {
    TraitStdinConfig {
        enabled: table.get("enabled").and_then(|v| v.as_bool()),
        exclude_missing: table.get("exclude_missing").and_then(|v| v.as_bool()),
        resolve_relative_to_root: table
            .get("resolve_relative_to_root")
            .and_then(|v| v.as_bool()),
        notes: table
            .get("notes")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    }
}

fn parse_traits_section(table: &toml::value::Table) -> TraitsConfig {
    TraitsConfig {
        content_search: table
            .get("content_search")
            .and_then(|v| v.as_table())
            .map(parse_trait_content_search_section),
        separator_merge: table
            .get("separator_merge")
            .and_then(|v| v.as_table())
            .map(parse_trait_placeholder_section),
        stdin: table
            .get("stdin")
            .and_then(|v| v.as_table())
            .map(parse_trait_stdin_section),
        traversal_budget: table
            .get("traversal_budget")
            .and_then(|v| v.as_table())
            .map(parse_trait_traversal_budget_section),
        trace_id: table
            .get("trace_id")
            .and_then(|v| v.as_table())
            .map(parse_trait_trace_id_section),
    }
}

fn contains_hierarchical_files(dir: &Path) -> bool {
    for entry in WalkDir::new(dir)
        .max_depth(3)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem.contains('.') || stem.contains('_') || stem.contains('-') {
            return true;
        }
    }
    false
}

fn detect_separator(dir: &Path) -> char {
    let mut files_with_sep = BTreeMap::from([('.', 0usize), ('_', 0usize), ('-', 0usize)]);
    let mut total_hits = BTreeMap::from([('.', 0usize), ('_', 0usize), ('-', 0usize)]);

    for entry in WalkDir::new(dir)
        .max_depth(6)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) else {
            continue;
        };

        for sep in ['.', '_', '-'] {
            let hits = stem.matches(sep).count();
            if hits > 0 {
                *files_with_sep.get_mut(&sep).unwrap() += 1;
                *total_hits.get_mut(&sep).unwrap() += hits;
            }
        }
    }

    let mut best = '.';
    for candidate in ['.', '_', '-'] {
        let candidate_tuple = (
            files_with_sep.get(&candidate).copied().unwrap_or(0),
            total_hits.get(&candidate).copied().unwrap_or(0),
        );
        let best_tuple = (
            files_with_sep.get(&best).copied().unwrap_or(0),
            total_hits.get(&best).copied().unwrap_or(0),
        );
        if candidate_tuple > best_tuple {
            best = candidate;
        }
    }

    best
}

fn render_config_toml(lanes: &[LaneConfig]) -> String {
    let mut content = String::new();
    content.push_str("# Generated by `recur init`\n\n");

    for lane in lanes {
        content.push_str(&format!("[{}]\n", lane.name));
        content.push_str(&format!(
            "dir = \"{}\"\n",
            normalize_path_for_config(&lane.dir)
        ));
        content.push_str(&format!("sep = \"{}\"\n\n", lane.sep));
    }

    content.push_str("[checkpoint]\n");
    content.push_str("file = \".recur/checkpoints.md\"\n");
    content.push_str("root_pattern = \"**\"\n\n");

    content.push_str("[status]\n");
    content.push_str("current_suffix = \".current.md\"\n");
    content.push_str("todo_suffix = \".todo.md\"\n");
    content.push_str("complete_suffix = \".complete.md\"\n");
    content.push_str("\n[lanes]\n");
    // Warp inventory policy is explicit; existing configs use the same defaults.
    content.push_str("root = \"lanes/\"\n");
    content.push_str("entry_suffix = \".recur.md\"\n");
    content.push_str("\n[warp.discovery]\nroots = [\".\"]\nexclude_dirs = [\".git\", \"target\", \"build\", \"dist\", \"node_modules\", \"fixtures\"]\n");
    content.push_str("\n[reveal]\n");
    content.push_str(&format!("mode = \"{}\"\n", DEFAULT_REVEAL_MODE));
    content.push_str(&format!(
        "entry_suffix = \"{}\"\n",
        DEFAULT_REVEAL_ENTRY_SUFFIX
    ));
    content.push_str(&format!("trust = \"{}\"\n", DEFAULT_REVEAL_TRUST));
    content.push_str(&format!("max_threads = {}\n", DEFAULT_REVEAL_MAX_THREADS));
    content.push_str(&format!(
        "skip_persona_if_known = {}\n",
        DEFAULT_REVEAL_SKIP_PERSONA_IF_KNOWN
    ));
    content.push_str("\n[reveal.order]\n");
    content.push_str("steps = [\n");
    for step in DEFAULT_REVEAL_ORDER_STEPS {
        content.push_str(&format!("  \"{}\",\n", step));
    }
    content.push_str("]\n");
    content.push_str("\n[reveal.merge]\n");
    content.push_str("default_role = \"additive\"\n");
    content.push_str("default_handoff = \"verify passes and lane truth updated\"\n");
    content.push_str("default_touch = \"declared-by-lane\"\n");
    content.push_str("\n[reveal.rank]\n");
    content.push_str("prefer_current = true\n");
    content.push_str("prefer_trigger_event = true\n");
    content.push_str("prefer_recurring = true\n");
    content.push_str("prefer_complete = false\n");
    content.push_str(crate::reveal_profiles::DEFAULTS);
    content.push_str("\n[traversal]\n");
    content.push_str("max_depth = 5\n");
    content.push_str("depth_guard = \"hard-fail\"\n");
    content.push_str(&crate::capability_traits::init_sections());
    content.push_str("\n[traits.content_search]\n");
    content.push_str("enabled = true\n");
    content.push_str("max_file_bytes = 1048576\n");
    content.push_str("skip_binary_files = true\n");
    content.push_str(
        "notes = \"Project-specific content search limits and binary handling policy.\"\n",
    );
    content.push_str("\n[traits.separator_merge]\n");
    content.push_str("enabled = true\n");
    content.push_str("notes = \"Project-specific separator merge tuning placeholder.\"\n");
    content.push_str("\n[traits.stdin]\n");
    content.push_str("enabled = true\n");
    content.push_str("exclude_missing = false\n");
    content.push_str("resolve_relative_to_root = true\n");
    content.push_str("notes = \"Project-specific stdin path resolution and filtering policy.\"\n");
    content.push_str("\n[traits.traversal_budget]\n");
    content.push_str("enabled = true\n");
    content.push_str("max_depth = 5\n");
    content.push_str("depth_guard = \"hard-fail\"\n");
    content.push_str("notes = \"Preferred trait-level traversal budget overrides.\"\n");
    content.push_str("\n[traits.trace_id]\n");
    content.push_str("enabled = true\n");
    content.push_str("producer_keywords = \"publish,send,emit,enqueue\"\n");
    content.push_str("consumer_keywords = \"subscribe,queuebind,routingkey,consumer\"\n");
    content.push_str("trigger_keywords = \"register(,registerrule,register,routing pattern,*.\"\n");
    content.push_str("notes = \"Project-specific trace-id role classification keywords.\"\n");

    content
}

fn normalize_root(root: &Path) -> PathBuf {
    if root.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        root.to_path_buf()
    }
}

fn normalize_lane_name(raw: &str) -> String {
    let mut name = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();

    while name.contains("--") {
        name = name.replace("--", "-");
    }
    name = name.trim_matches('-').to_string();

    if name.is_empty() {
        "lane".to_string()
    } else {
        name
    }
}

fn normalize_path_for_config(path: &Path) -> String {
    let mut raw = path.to_string_lossy().replace('\\', "/");
    if raw == "." {
        return "./".to_string();
    }
    if !raw.ends_with('/') {
        raw.push('/');
    }
    raw
}

fn normalize_path_for_compare(path: &Path) -> String {
    let mut raw = path.to_string_lossy().replace('\\', "/");
    while raw.ends_with('/') {
        raw.pop();
    }
    while raw.starts_with("./") {
        raw = raw[2..].to_string();
    }
    raw.to_ascii_lowercase()
}

fn normalized_components(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().to_ascii_lowercase()),
            _ => None,
        })
        .collect()
}

fn is_prefix(prefix: &[String], target: &[String]) -> bool {
    if prefix.len() > target.len() {
        return false;
    }
    prefix
        .iter()
        .zip(target.iter())
        .all(|(left, right)| left == right)
}

fn should_skip_directory_name(name: &str) -> bool {
    name.starts_with('.')
        || matches!(
            name,
            "target" | "node_modules" | "vendor" | "dist" | "build"
        )
}

fn lane_order(dir: &Path) -> usize {
    match normalize_path_for_compare(dir).as_str() {
        "src" => 0,
        "docs" => 1,
        "julia-tests" => 2,
        "tests" => 3,
        "test" => 4,
        "scripts" => 5,
        _ => 100,
    }
}

fn sort_lanes(lanes: &mut [LaneConfig]) {
    lanes.sort_by(|a, b| {
        lane_order(&a.dir)
            .cmp(&lane_order(&b.dir))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| {
                normalize_path_for_compare(&a.dir).cmp(&normalize_path_for_compare(&b.dir))
            })
    });
}

fn uniquify_lane_names(lanes: &mut [LaneConfig]) {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();

    for lane in lanes {
        let base_name = lane.name.clone();
        let entry = seen.entry(base_name.clone()).or_insert(0);
        *entry += 1;

        if *entry > 1 {
            lane.name = format!("{}-{}", base_name, *entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parse_flexible_config_keeps_lanes_and_optional_sections() {
        let root = PathBuf::from("C:/tmp/project");
        let config_path = root.join(".recur/config.toml");
        let text = r#"
[src]
dir = "src/"
sep = "_"
extra = "ignored"

[docs]
dir = "docs/"
sep = "."

[checkpoint]
file = ".recur/checkpoints.md"
root_pattern = "**"

[status]
current_suffix = ".current.md"

[reveal]
mode = "single-thread"
entry_suffix = ".recur.md"
trust = "config-first"
max_threads = 1
skip_persona_if_known = true

[reveal.order]
steps = ["persona", "agent", "pull.first"]

[reveal.merge]
default_role = "additive"

[reveal.rank]
prefer_current = true
prefer_complete = false

[traversal]
max_depth = 7
depth_guard = "clamp"

[traits.content_search]
enabled = true
max_file_bytes = 2048
skip_binary_files = false
notes = "content search trait placeholder"

[traits.stdin]
enabled = true
exclude_missing = true
resolve_relative_to_root = false
notes = "stdin trait placeholder"

[traits.traversal_budget]
enabled = true
max_depth = 11
depth_guard = "clamp"
notes = "traversal budget trait placeholder"

[traits.trace_id]
enabled = true
producer_keywords = "publish,send"
consumer_keywords = "subscribe,queuebind"
trigger_keywords = "register(,routing pattern"
notes = "trace-id trait placeholder"

[misc]
foo = "bar"
"#;

        let config = RecurConfig::from_toml(root, config_path, text).unwrap();
        assert_eq!(config.lanes.len(), 2);
        assert_eq!(config.lanes[0].name, "src");
        assert_eq!(config.lanes[0].sep, '_');
        assert!(config.checkpoint.is_some());
        assert!(config.status.is_some());
        assert!(config.traversal.is_some());
        assert!(config.reveal.is_some());
        assert_eq!(config.traversal.as_ref().and_then(|t| t.max_depth), Some(7));
        assert_eq!(
            config
                .traversal
                .as_ref()
                .and_then(|t| t.depth_guard.as_deref()),
            Some("clamp")
        );
        assert!(config.traits.is_some());
        assert_eq!(
            config
                .reveal
                .as_ref()
                .and_then(|r| r.entry_suffix.as_deref()),
            Some(".recur.md")
        );
        assert_eq!(
            config
                .reveal
                .as_ref()
                .and_then(|r| r.order.as_ref())
                .map(|order| order.steps.clone()),
            Some(vec![
                "persona".to_string(),
                "agent".to_string(),
                "pull.first".to_string()
            ])
        );
        assert_eq!(
            config
                .reveal
                .as_ref()
                .and_then(|r| r.rank.as_ref())
                .and_then(|rank| rank.prefer_current),
            Some(true)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.content_search.as_ref())
                .and_then(|s| s.enabled),
            Some(true)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.content_search.as_ref())
                .and_then(|s| s.max_file_bytes),
            Some(2048)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.content_search.as_ref())
                .and_then(|s| s.skip_binary_files),
            Some(false)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.traversal_budget.as_ref())
                .and_then(|tb| tb.max_depth),
            Some(11)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.stdin.as_ref())
                .and_then(|s| s.exclude_missing),
            Some(true)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.stdin.as_ref())
                .and_then(|s| s.resolve_relative_to_root),
            Some(false)
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.trace_id.as_ref())
                .and_then(|s| s.producer_keywords.as_deref()),
            Some("publish,send")
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.trace_id.as_ref())
                .and_then(|s| s.consumer_keywords.as_deref()),
            Some("subscribe,queuebind")
        );
        assert_eq!(
            config
                .traits
                .as_ref()
                .and_then(|t| t.trace_id.as_ref())
                .and_then(|s| s.trigger_keywords.as_deref()),
            Some("register(,routing pattern")
        );
    }

    #[test]
    fn separator_for_dir_matches_lane_and_nested_paths() {
        let config = RecurConfig {
            project_root: PathBuf::from("C:/work/recur"),
            config_path: PathBuf::from("C:/work/recur/.recur/config.toml"),
            lanes: vec![
                LaneConfig {
                    name: "src".to_string(),
                    dir: PathBuf::from("src"),
                    sep: '_',
                },
                LaneConfig {
                    name: "docs".to_string(),
                    dir: PathBuf::from("docs"),
                    sep: '.',
                },
            ],
            checkpoint: None,
            status: None,
            traversal: None,
            reveal: None,
            traits: None,
        };

        assert_eq!(config.separator_for_dir(Path::new("src")), Some('_'));
        assert_eq!(config.separator_for_dir(Path::new("src/nested")), Some('_'));
        assert_eq!(config.separator_for_dir(Path::new("docs")), Some('.'));
        assert_eq!(config.separator_for_dir(Path::new(".")), None);
    }

    #[test]
    fn discover_lanes_detects_common_project_layout() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::create_dir_all(root.join("julia-tests")).unwrap();

        fs::write(root.join("src/main_command_find_impl.rs"), "").unwrap();
        fs::write(root.join("docs/main.command.find.readme.md"), "").unwrap();
        fs::write(root.join("julia-tests/main.command.find.test.jl"), "").unwrap();

        let lanes = discover_lanes(root).unwrap();
        let by_name: BTreeMap<String, char> = lanes
            .iter()
            .map(|lane| (lane.name.clone(), lane.sep))
            .collect();

        assert_eq!(by_name.get("src"), Some(&'_'));
        assert_eq!(by_name.get("docs"), Some(&'.'));
        assert_eq!(by_name.get("julia-tests"), Some(&'.'));
    }

    #[test]
    fn init_project_creates_config_and_checkpoints() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main_command_tree_impl.rs"), "").unwrap();

        let result = init_project(root, false).unwrap();
        assert!(Path::new(&result.config_path).exists());
        assert!(root.join(".recur/checkpoints.md").exists());

        let config_text = fs::read_to_string(root.join(".recur/config.toml")).unwrap();
        assert!(config_text.contains("[src]"));
        assert!(config_text.contains("sep = \"_\""));
        assert!(config_text.contains("[traversal]"));
        assert!(config_text.contains("max_depth = 5"));
        assert!(config_text.contains("depth_guard = \"hard-fail\""));
        assert!(config_text.contains("[reveal]"));
        assert!(config_text.contains("entry_suffix = \".recur.md\""));
        assert!(config_text.contains("[reveal.order]"));
        assert!(config_text.contains("\"pull.first\""));
        assert!(config_text.contains("[reveal.rank]"));
        assert!(config_text.contains("[traits.content_search]"));
        assert!(config_text.contains("max_file_bytes = 1048576"));
        assert!(config_text.contains("skip_binary_files = true"));
        assert!(config_text.contains("[traits.separator_merge]"));
        assert!(config_text.contains("[traits.stdin]"));
        assert!(config_text.contains("exclude_missing = false"));
        assert!(config_text.contains("resolve_relative_to_root = true"));
        assert!(config_text.contains("[traits.traversal_budget]"));
        assert!(config_text.contains("[traits.trace_id]"));
        for skill in [
            "recur-expert",
            "recur-warp",
            "recur-lang",
            "recur-watch",
            "recur-trace-id",
            "recur-demo-tests",
        ] {
            assert!(config_text.contains(&format!("[reveal.skills.{skill}]")));
        }
        init_project(root, false).unwrap();
        assert_eq!(
            fs::read_to_string(root.join(".recur/config.toml")).unwrap(),
            config_text
        );
    }

    #[test]
    fn init_existing_config_adds_only_missing_skills_and_preserves_opt_out() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join(".recur")).unwrap();
        let original = "# Local choices\n[custom]\ndir='.'\nsep='-'\n[reveal.personas]\n[reveal.skills.recur-warp]\npath='guidance/nested/warp.md'\n[warp.dispatch]\nenabled=false\n";
        fs::write(root.join(".recur/config.toml"), original).unwrap();
        let result = init_project(root, false).unwrap();
        assert_eq!(result.lanes[0].name, "custom");
        let after = fs::read_to_string(root.join(".recur/config.toml")).unwrap();
        let value: toml::Value = toml::from_str(&after).unwrap();
        assert!(after.contains("# Local choices"));
        assert_eq!(value["custom"]["sep"].as_str(), Some("-"));
        assert_eq!(value["warp"]["dispatch"]["enabled"].as_bool(), Some(false));
        assert_eq!(
            value["reveal"]["skills"]["recur-warp"]["path"].as_str(),
            Some("guidance/nested/warp.md")
        );
        assert!(value["reveal"]["personas"].as_table().unwrap().is_empty());
        assert!(value["reveal"]["skills"].get("recur-demo-tests").is_some());
        init_project(root, false).unwrap();
        assert_eq!(
            fs::read_to_string(root.join(".recur/config.toml")).unwrap(),
            after
        );
        let empty = "[reveal.agents]\n[reveal.personas]\n[reveal.skills]\n";
        fs::write(root.join(".recur/config.toml"), empty).unwrap();
        init_project(root, false).unwrap();
        assert_eq!(
            fs::read_to_string(root.join(".recur/config.toml")).unwrap(),
            empty
        );
    }

    #[test]
    fn init_project_deduplicates_colliding_lane_names() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("test-quick")).unwrap();
        fs::create_dir_all(root.join("test_quick")).unwrap();

        fs::write(root.join("test-quick/main-command-tree-notes.md"), "").unwrap();
        fs::write(root.join("test_quick/main.command.tree.readme.md"), "").unwrap();

        init_project(root, false).unwrap();

        let config_text = fs::read_to_string(root.join(".recur/config.toml")).unwrap();
        assert!(config_text.contains("[test-quick]"));
        assert!(config_text.contains("dir = \"test-quick/\""));
        assert!(config_text.contains("[test-quick-2]"));
        assert!(config_text.contains("dir = \"test_quick/\""));

        let loaded = load_from_root(root)
            .unwrap()
            .expect("generated config should parse");
        let lane_dirs: BTreeMap<String, String> = loaded
            .lanes
            .iter()
            .map(|lane| (lane.name.clone(), normalize_path_for_compare(&lane.dir)))
            .collect();

        assert_eq!(lane_dirs.get("test-quick"), Some(&"test-quick".to_string()));
        assert_eq!(
            lane_dirs.get("test-quick-2"),
            Some(&"test_quick".to_string())
        );
    }

    #[test]
    fn analyze_project_reports_additions_and_separator_changes() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::create_dir_all(root.join(".recur")).unwrap();

        fs::write(root.join("src/main_command_tree_impl.rs"), "").unwrap();
        fs::write(root.join("docs/main.command.tree.readme.md"), "").unwrap();

        let config = r#"
[src]
dir = "src/"
sep = "."
"#;
        fs::write(root.join(".recur/config.toml"), config).unwrap();

        let report = analyze_project(root).unwrap();
        assert!(report.config_found);
        assert_eq!(report.additions.len(), 1);
        assert_eq!(report.additions[0].name, "docs");
        assert_eq!(report.separator_updates.len(), 1);
        assert_eq!(report.separator_updates[0].name, "src");
        assert_eq!(report.separator_updates[0].suggested_sep, "_");
    }
}
