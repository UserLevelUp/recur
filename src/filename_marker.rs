//! Shared interpretation of a literal Eventness marker at the end of a filename hierarchy.
use crate::{project_config, warp_policy::WarpPolicy};
use anyhow::{ensure, Context, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

struct Rule {
    marker: String,
    class: &'static str,
    source: String,
    priority: u8,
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

/// Naming policy shared by status inventory and filename queries.
pub struct MarkerSettings {
    pub config: Option<project_config::RecurConfig>,
    pub lane: Option<PathBuf>,
    pub separator: Option<char>,
    status: Option<toml::Value>,
    warp: WarpPolicy,
}

impl MarkerSettings {
    pub fn load(root: &Path) -> Result<Self> {
        let config = project_config::load_nearest(root)?;
        let raw: Option<toml::Value> = config
            .as_ref()
            .map(|c| -> Result<_> { Ok(toml::from_str(&fs::read_to_string(&c.config_path)?)?) })
            .transpose()?;
        let status = raw.and_then(|mut value| value.as_table_mut()?.remove("status"));
        ensure!(
            status.as_ref().is_none_or(|s| s.is_table()),
            "status must be a table"
        );
        let lane = status_field(status.as_ref(), "dir")?
            .map(|dir| -> Result<_> {
                let dir = Path::new(dir);
                ensure!(
                    !dir.as_os_str().is_empty()
                        && dir.components().all(|c| matches!(
                            c,
                            std::path::Component::Normal(_) | std::path::Component::CurDir
                        )),
                    "status.dir must be a contained relative directory"
                );
                Ok(config
                    .as_ref()
                    .expect("status comes from project config")
                    .project_root
                    .join(dir))
            })
            .transpose()?;
        let separator = status_field(status.as_ref(), "sep")?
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
        Ok(Self {
            config,
            lane,
            separator,
            status,
            warp: WarpPolicy::load_groups(root)?,
        })
    }

    pub fn rules(&self, sep: char) -> Result<MarkerRules> {
        MarkerRules::new(self.status.as_ref(), &self.warp, sep)
    }
}

pub struct MarkerRules {
    sep: char,
    rules: Vec<Rule>,
}

impl MarkerRules {
    fn new(status: Option<&toml::Value>, warp: &WarpPolicy, sep: char) -> Result<Self> {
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
        for (group, suffixes) in [
            ("active", &warp.active),
            ("complete", &warp.complete),
            ("interesting", &warp.interesting),
            ("blocked", &warp.blocked),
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
        rules.sort_by_key(|r| (r.priority, std::cmp::Reverse(r.marker.len())));
        Ok(Self { sep, rules })
    }

    fn matched<'a>(&'a self, stem: &'a str) -> Option<(&'a str, &'a str, Option<&'a Rule>)> {
        let (name, ending) = stem.rsplit_once(self.sep)?;
        if stem.split(self.sep).any(str::is_empty) {
            return None;
        }
        for rule in &self.rules {
            if let Some(subject) = stem
                .strip_suffix(&rule.marker)
                .and_then(|s| s.strip_suffix(self.sep))
            {
                return Some((subject, &rule.marker, Some(rule)));
            }
        }
        Some((name, ending, None))
    }

    pub fn classify<'a>(
        &'a self,
        stem: &'a str,
        include_observed: bool,
    ) -> Option<(&'a str, &'a str, &'static str, String)> {
        let (subject, marker, rule) = self.matched(stem)?;
        let Some(rule) = rule else {
            return include_observed
                .then(|| (subject, marker, "observed", "observed_ending".into()));
        };
        let tied: Vec<_> = self
            .rules
            .iter()
            .filter(|r| r.priority == rule.priority && r.marker == marker)
            .collect();
        let class = if tied.iter().any(|r| r.class != rule.class) {
            "ambiguous"
        } else {
            rule.class
        };
        let source = tied
            .iter()
            .map(|r| r.source.as_str())
            .collect::<Vec<_>>()
            .join(",");
        Some((subject, marker, class, source))
    }
}

pub struct MarkerFilter {
    pub literal: String,
    rules: BTreeMap<char, MarkerRules>,
    settings: MarkerSettings,
    root: PathBuf,
    requested: PathBuf,
    explicit: bool,
}

impl MarkerFilter {
    pub fn load(dir: &Path, marker: Option<String>, explicit: &[char]) -> Result<Option<Self>> {
        let Some(literal) = marker else {
            return Ok(None);
        };
        ensure!(!literal.is_empty(), "marker cannot be empty");
        let root = dir.canonicalize()?;
        let settings = MarkerSettings::load(&root)?;
        let mut separators = BTreeSet::from(['.']);
        separators.extend(explicit);
        if let Some(cfg) = &settings.config {
            separators.extend(cfg.lanes.iter().map(|l| l.sep));
        }
        separators.extend(settings.separator);
        let mut rules = BTreeMap::new();
        for sep in separators {
            rules.insert(sep, settings.rules(sep)?);
        }
        Ok(Some(Self {
            literal,
            rules,
            settings,
            root,
            requested: std::path::absolute(dir)?,
            explicit: !explicit.is_empty(),
        }))
    }

    pub fn separator(&self, directory: &Path, fallback: char) -> char {
        if self.explicit {
            return fallback;
        }
        let absolute = std::path::absolute(directory).unwrap_or_else(|_| directory.into());
        let normalized = absolute
            .strip_prefix(&self.requested)
            .map(|rel| self.root.join(rel))
            .unwrap_or(absolute);
        let configured = self
            .settings
            .config
            .as_ref()
            .and_then(|c| c.separator_for_dir(&normalized));
        if let Some(lane) = &self.settings.lane {
            if normalized.starts_with(lane) {
                return self.settings.separator.or(configured).unwrap_or(fallback);
            }
            return configured.unwrap_or(fallback);
        }
        configured.or(self.settings.separator).unwrap_or(fallback)
    }

    pub fn separators(&self) -> impl Iterator<Item = char> + '_ {
        self.rules.keys().copied()
    }

    /// Provenance for an implicit separator supplied by the status section.
    pub fn status_separator_source(&self, parent: &Path) -> Option<(&Path, &Path)> {
        let cfg = self.settings.config.as_ref()?;
        self.settings.separator?;
        if self.explicit {
            return None;
        }
        let lane = self.settings.lane.as_deref().unwrap_or(&cfg.project_root);
        if !parent.starts_with(lane)
            || (self.settings.lane.is_none() && cfg.separator_for_dir(parent).is_some())
        {
            return None;
        }
        Some((&cfg.config_path, lane))
    }

    pub fn matches(&self, path: &Path, separator: char) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        self.rules
            .get(&separator)
            .and_then(|r| r.matched(stem))
            .is_some_and(|(_, marker, _)| marker == self.literal)
    }
}
