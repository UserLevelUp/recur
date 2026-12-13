//! Implementation of the tree command (hierarchy visualization).
//!
//! This module maps to hierarchical name: main.command.tree.impl

use recur::filename_marker::MarkerFilter;
use recur::parser::{HierarchicalName, HierarchyPattern};
use recur::r#trait::read_resolved_paths_from_stdin;
use recur::search::{FileSearcher, SearchOptions};
use recur::tree::HierarchyTree;
use std::path::PathBuf;
use std::process;

pub fn execute_prefixes(
    options: recur::tree_prefixes::PrefixOptions,
    stdin: bool,
    count: bool,
    show_sep: bool,
    unicode: bool,
    json: bool,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    let input = if stdin {
        Some(read_resolved_paths_from_stdin(&options.root)?)
    } else {
        None
    };
    let report = recur::tree_prefixes::collect_with_marker(&options, input, marker)?;
    if json || !atty::is(atty::Stream::Stdout) {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!(
            "{}",
            recur::tree_prefixes::render(&report, count, show_sep, unicode)
        );
    }
    Ok(())
}

pub fn execute_configured(
    base: String,
    dir: PathBuf,
    max_depth: Option<usize>,
    show_count: bool,
    unicode: bool,
    stdin: bool,
    replace_default: Option<char>,
    show_sep: bool,
    json: bool,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    let cwd = std::env::current_dir()?;
    let lookup_dir = cwd.join(&dir);
    let Some(config) = recur::project_config::load_nearest(&lookup_dir)? else {
        return execute_with_separators(
            base,
            dir,
            max_depth,
            show_count,
            unicode,
            stdin,
            vec!['.'],
            replace_default,
            show_sep,
            json,
            marker,
        );
    };
    let query_separator = if base.contains('.') {
        '.'
    } else {
        let sep = config.separator_for_dir(&lookup_dir).unwrap_or('.');
        marker.map_or(sep, |m| m.separator(&dir, sep))
    };
    let display_separator = replace_default.unwrap_or(query_separator);
    let candidates = if stdin {
        read_resolved_paths_from_stdin(&dir)?
    } else {
        FileSearcher::new(SearchOptions {
            root: dir.clone(),
            max_depth,
            ..Default::default()
        })
        .find(&HierarchyPattern::parse("*")?)
    };
    let mut files = Vec::new();
    for path in candidates {
        let absolute = cwd.join(&path);
        let separator = config
            .separator_for_dir(absolute.parent().unwrap_or(&lookup_dir))
            .unwrap_or('.');
        let separator = marker.map_or(separator, |m| {
            m.separator(path.parent().unwrap_or(&dir), separator)
        });
        if marker.is_some_and(|m| !m.matches(&path, separator)) {
            continue;
        }
        let normalized_base = base.replace(query_separator, &separator.to_string());
        let pattern = HierarchyPattern::parse_with_separator(
            &format!("{normalized_base}{separator}**"),
            separator,
        )?;
        if let Some(filename) = path.file_name().and_then(|name| name.to_str()) {
            let stem = filename
                .rsplit_once('.')
                .map(|(stem, _)| stem)
                .unwrap_or(filename);
            if pattern.matches(&HierarchicalName::with_separator(stem, separator)) {
                files.push((path, separator));
            }
        }
    }
    if files.is_empty() {
        eprintln!("No files found starting with '{base}'");
        process::exit(1);
    }
    let normalized_base = base.replace(query_separator, &display_separator.to_string());
    let tree_base = tree_base_for_pattern(&normalized_base, display_separator);
    let tree = HierarchyTree::from_lane_paths(&tree_base, &files, display_separator, show_sep);
    if json || !atty::is(atty::Stream::Stdout) {
        println!("{}", tree.to_json());
    } else {
        print!("{}", tree.to_string(unicode));
        if show_count {
            let stats = tree.stats();
            println!(
                "\n{} files, {} directories (recursive)",
                stats.total_files, stats.total_dirs
            );
        }
    }
    Ok(())
}

/// Execute tree command with multiple separators support
pub fn execute_with_separators(
    base: String,
    dir: PathBuf,
    max_depth: Option<usize>,
    show_count: bool,
    unicode: bool,
    stdin: bool,
    separators: Vec<char>,
    replace_default: Option<char>,
    show_sep: bool,
    mut json: bool,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    // Auto-enable JSON when output is piped (not going to terminal)
    if !json && !atty::is(atty::Stream::Stdout) {
        json = true;
    }

    // If only one separator, use simple path
    if separators.len() == 1 && replace_default.is_none() && !show_sep {
        return execute_single_separator(
            base,
            dir,
            max_depth,
            show_count,
            unicode,
            stdin,
            separators[0],
            json,
            marker,
        );
    }

    // Multi-separator: collect files from all separators
    let mut all_files = Vec::new();
    let mut file_separators: std::collections::HashMap<PathBuf, char> =
        std::collections::HashMap::new();

    let input = stdin
        .then(|| read_resolved_paths_from_stdin(&dir))
        .transpose()?;
    for sep in &separators {
        let files = find_files_for_separator(&base, &dir, max_depth, input.as_deref(), *sep)?;

        for file in files {
            if marker.is_some_and(|m| !m.matches(&file, *sep)) {
                continue;
            }
            let first = file_separators.insert(file.clone(), *sep).is_none();
            if first || marker.is_none() {
                all_files.push(file);
            }
        }
    }

    if all_files.is_empty() {
        eprintln!("No files found starting with '{}'", base);
        process::exit(1);
    }

    // Normalize paths to tree separator for consistent hierarchy
    let tree_separator = replace_default.unwrap_or(separators[0]);
    let normalized_files: Vec<PathBuf> = all_files
        .iter()
        .map(|path| {
            let original_sep = file_separators.get(path).copied().unwrap_or(separators[0]);
            normalize_path_separator(path, original_sep, tree_separator)
        })
        .collect();

    // Apply separator markers if requested (only for multi-separator queries)
    let show_markers = show_sep && separators.len() > 1;
    let tree_files: Vec<PathBuf> = if show_markers {
        normalized_files
            .iter()
            .map(|path| {
                let original_path = all_files
                    .iter()
                    .find(|p| {
                        normalize_path_separator(
                            p,
                            file_separators.get(&**p).copied().unwrap_or(separators[0]),
                            tree_separator,
                        ) == *path
                    })
                    .unwrap_or(path);

                let sep = file_separators
                    .get(&**original_path)
                    .copied()
                    .unwrap_or(separators[0]);

                if let Some(filename) = path.file_name() {
                    let marked_filename = format!("{} [{}]", filename.to_string_lossy(), sep);
                    let mut marked_path = path.clone();
                    marked_path.set_file_name(marked_filename);
                    marked_path
                } else {
                    path.clone()
                }
            })
            .collect()
    } else {
        normalized_files.clone()
    };

    let normalized_base = normalize_pattern_for_separator(&base, tree_separator);
    let tree_base = tree_base_for_pattern(&normalized_base, tree_separator);
    let tree = HierarchyTree::from_paths_with_separator(tree_base, &tree_files, tree_separator);

    if json {
        println!("{}", tree.to_json());
    } else {
        print!("{}", tree.to_string(unicode));

        if show_count {
            let stats = tree.stats();
            println!(
                "\n{} files, {} directories (recursive)",
                stats.total_files, stats.total_dirs
            );
        }
    }

    Ok(())
}

/// Find files for a specific separator
fn find_files_for_separator(
    base: &str,
    dir: &PathBuf,
    max_depth: Option<usize>,
    input: Option<&[PathBuf]>,
    separator: char,
) -> anyhow::Result<Vec<PathBuf>> {
    let normalized_base = normalize_pattern_for_separator(base, separator);
    let pattern = HierarchyPattern::parse_with_separator(
        &format!("{}{}**", normalized_base, separator),
        separator,
    )?;

    if let Some(input) = input {
        Ok(input
            .iter()
            .filter(|p| {
                if let Some(filename) = p.file_name().and_then(|n| n.to_str()) {
                    let name_without_ext = filename
                        .rsplit_once('.')
                        .map(|(name, _)| name)
                        .unwrap_or(filename);
                    let hier_name = HierarchicalName::with_separator(name_without_ext, separator);
                    pattern.matches(&hier_name)
                } else {
                    false
                }
            })
            .cloned()
            .collect())
    } else {
        let options = SearchOptions {
            root: dir.clone(),
            max_depth,
            ..Default::default()
        };

        let searcher = FileSearcher::new(options);
        Ok(searcher.find(&pattern))
    }
}

fn normalize_pattern_for_separator(pattern: &str, target_separator: char) -> String {
    let mut normalized = pattern.to_string();

    for source_sep in ['.', '_', '-', '/'] {
        if source_sep != target_separator {
            normalized = normalized.replace(source_sep, &target_separator.to_string());
        }
    }

    normalized
}

/// Return the literal hierarchy prefix that can safely anchor a rendered tree.
///
/// `tree main` is a base query and therefore keeps `main` as its root. A full
/// wildcard query such as `main.**.current.**` still has `main` as a useful
/// root, but the wildcard expression itself cannot be used as a literal prefix
/// by `HierarchyTree`.
fn tree_base_for_pattern(pattern: &str, separator: char) -> String {
    let prefix: Vec<&str> = pattern
        .split(separator)
        .take_while(|part| !part.contains('*'))
        .collect();
    if prefix.is_empty() {
        pattern.to_string()
    } else {
        prefix.join(&separator.to_string())
    }
}

fn execute_single_separator(
    base: String,
    dir: PathBuf,
    max_depth: Option<usize>,
    show_count: bool,
    unicode: bool,
    stdin: bool,
    separator: char,
    json: bool,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    // Find all files starting with base (recursive).
    let pattern =
        HierarchyPattern::parse_with_separator(&format!("{}{}**", base, separator), separator)?;

    let mut files = if stdin {
        // Read paths from stdin and filter by pattern.
        read_resolved_paths_from_stdin(&dir)?
            .into_iter()
            .filter(|p| {
                if let Some(filename) = p.file_name().and_then(|n| n.to_str()) {
                    let name_without_ext = filename
                        .rsplit_once('.')
                        .map(|(name, _)| name)
                        .unwrap_or(filename);
                    let hier_name = HierarchicalName::with_separator(name_without_ext, separator);
                    pattern.matches(&hier_name)
                } else {
                    false
                }
            })
            .collect()
    } else {
        let options = SearchOptions {
            root: dir,
            max_depth,
            ..Default::default()
        };

        let searcher = FileSearcher::new(options);
        searcher.find(&pattern)
    };

    if let Some(marker) = marker {
        files.retain(|p| marker.matches(p, separator));
    }
    if files.is_empty() {
        eprintln!("No files found starting with '{}'", base);
        process::exit(1);
    }

    let tree_base = tree_base_for_pattern(&base, separator);
    let tree = HierarchyTree::from_paths_with_separator(tree_base, &files, separator);

    if json {
        println!("{}", tree.to_json());
    } else {
        print!("{}", tree.to_string(unicode));

        if show_count {
            let stats = tree.stats();
            println!(
                "\n{} files, {} directories (recursive)",
                stats.total_files, stats.total_dirs
            );
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::tree_base_for_pattern;

    #[test]
    fn tree_base_for_pattern_stops_before_a_wildcard_segment() {
        assert_eq!(tree_base_for_pattern("main.**.current.**", '.'), "main");
        assert_eq!(tree_base_for_pattern("main.command", '.'), "main.command");
    }
}

/// Normalize a file path's separator to a different character
///
/// Replaces the hierarchy separator in the filename (not directory path)
/// while preserving file extensions.
///
/// Example:
///   main_command_files_impl.rs -> main.command.files.impl.rs
///   (when normalizing '_' to '.')
fn normalize_path_separator(path: &PathBuf, from_sep: char, to_sep: char) -> PathBuf {
    // If separators are the same, no normalization needed
    if from_sep == to_sep {
        return path.clone();
    }

    if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
        // Split into base name and extension
        let (base, ext) = filename
            .rsplit_once('.')
            .map(|(b, e)| (b, Some(e)))
            .unwrap_or((filename, None));

        // Replace separator in base name
        let normalized_base = base.replace(from_sep, &to_sep.to_string());

        // Reconstruct filename with extension
        let normalized_filename = if let Some(e) = ext {
            format!("{}.{}", normalized_base, e)
        } else {
            normalized_base
        };

        // Reconstruct path with normalized filename
        let mut normalized_path = path.clone();
        normalized_path.set_file_name(normalized_filename);
        normalized_path
    } else {
        path.clone()
    }
}
