//! Implementation of the files command (standard file-list based).
//!
//! This module maps to hierarchical name: main.command.files.impl

use crate::main_command_files_stdin;
use recur::filename_marker::MarkerFilter;
use recur::output::{JsonFormatter, TerminalFormatter};
use recur::parser::{HierarchicalName, HierarchyPattern};
use recur::r#trait::read_resolved_paths_from_stdin;
use recur::search::{FileSearcher, SearchOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process;

// defines: main.command.usability.quick_fixes.path_pipeline
pub fn execute_paths(
    pattern: &str,
    dir: &Path,
    ext: Option<&str>,
    ignore_case: bool,
    min_depth: usize,
    max_depth: Option<usize>,
    stdin: bool,
    separators: &[char],
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    validate_depth(min_depth, max_depth)?;
    let paths = stdin
        .then(|| read_resolved_paths_from_stdin(dir))
        .transpose()?;
    let input = paths
        .as_deref()
        .map_or(FileInput::Directory, FileInput::Paths);
    let mut files = Vec::new();
    for &separator in separators {
        files.extend(find_files_for_separator(
            pattern,
            dir,
            ext,
            ignore_case,
            min_depth,
            max_depth,
            input,
            separator,
            marker,
        )?);
    }
    if files.is_empty() {
        process::exit(1);
    }
    write_paths(files, BufWriter::new(std::io::stdout().lock()))
}

fn write_paths(mut files: Vec<PathBuf>, mut output: impl Write) -> anyhow::Result<()> {
    files.sort();
    files.dedup();
    // Validate all paths before writing. The existing stdin path reader trims
    // record boundaries, so some filesystem names cannot make a round trip.
    let mut lines = Vec::with_capacity(files.len());
    for path in &files {
        let text = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("--paths cannot encode non-UTF-8 path {path:?}"))?;
        anyhow::ensure!(
            !text.is_empty() && text.trim() == text && !text.contains(['\r', '\n']),
            "--paths cannot represent path {path:?} as a single untrimmed line"
        );
        lines.push(text);
    }
    for line in lines {
        writeln!(output, "{line}")?;
    }
    output.flush()?;
    Ok(())
}

#[derive(Clone, Copy)]
enum FileInput<'a> {
    Directory,
    Stdin,
    Paths(&'a [PathBuf]),
}

impl FileInput<'_> {
    fn legacy(stdin: bool) -> Self {
        if stdin {
            Self::Stdin
        } else {
            Self::Directory
        }
    }
}

fn validate_depth(min_depth: usize, max_depth: Option<usize>) -> anyhow::Result<()> {
    if let Some(max) = max_depth {
        anyhow::ensure!(
            min_depth <= max,
            "--min-depth ({min_depth}) cannot be greater than --max-depth ({max})"
        );
    }
    Ok(())
}

/// Execute files command with multiple separators support
pub fn execute_with_separators(
    pattern: String,
    dir: PathBuf,
    ext: Option<String>,
    ignore_case: bool,
    min_depth: usize,
    max_depth: Option<usize>,
    count_only: bool,
    stdin: bool,
    separators: Vec<char>,
    replace_default: Option<char>,
    show_sep: bool,
    mut json: bool,
    color: bool,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    // Auto-enable JSON when output is piped (not going to terminal)
    if !json && !atty::is(atty::Stream::Stdout) {
        json = true;
    }
    validate_depth(min_depth, max_depth)?;

    // If only one separator, use simple path
    if separators.len() == 1 && replace_default.is_none() && !show_sep {
        return execute_single_separator(
            pattern,
            dir,
            ext,
            ignore_case,
            min_depth,
            max_depth,
            count_only,
            stdin,
            separators[0],
            json,
            color,
            marker,
        );
    }

    // Multi-separator: collect files from all separators
    let mut all_files = Vec::new();
    let mut file_separators: std::collections::HashMap<PathBuf, char> =
        std::collections::HashMap::new();

    let paths = stdin
        .then(|| read_resolved_paths_from_stdin(&dir))
        .transpose()?;
    let input = paths
        .as_deref()
        .map_or(FileInput::Directory, FileInput::Paths);
    for sep in &separators {
        let files = find_files_for_separator(
            &pattern,
            &dir,
            ext.as_deref(),
            ignore_case,
            min_depth,
            max_depth,
            input,
            *sep,
            marker,
        )?;

        for file in files {
            let source_sep =
                marker.map_or(*sep, |m| m.separator(file.parent().unwrap_or(&dir), *sep));
            let first = file_separators.insert(file.clone(), source_sep).is_none();
            if first || marker.is_none() {
                all_files.push(file);
            }
        }
    }

    // Apply normalization if requested
    let display_files: Vec<PathBuf> = if let Some(replace_sep) = replace_default {
        all_files
            .iter()
            .map(|path| {
                let original_sep = file_separators.get(path).copied().unwrap_or(separators[0]);
                normalize_path_separator(path, original_sep, replace_sep)
            })
            .collect()
    } else {
        all_files.clone()
    };

    // Apply separator markers if requested (only for multi-separator queries)
    let show_markers = show_sep && (separators.len() > 1 || marker.is_some());

    if count_only {
        println!("{} files", display_files.len());
    } else if json {
        let output = JsonFormatter::format_file_list(&display_files);
        println!("{}", output);
    } else if show_markers {
        // Show separator markers: filename [sep]
        for (path, original_path) in display_files.iter().zip(&all_files) {
            let sep = file_separators
                .get(original_path)
                .copied()
                .unwrap_or(separators[0]);
            println!("{} [{}]", path.display(), sep);
        }
    } else {
        let mut formatter = TerminalFormatter::new(color);
        formatter.print_file_list(&display_files);
    }

    if all_files.is_empty() {
        process::exit(1);
    }

    Ok(())
}

/// Find files for a specific separator
fn find_files_for_separator(
    pattern_str: &str,
    dir: &Path,
    ext: Option<&str>,
    ignore_case: bool,
    min_depth: usize,
    max_depth: Option<usize>,
    input: FileInput<'_>,
    separator: char,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<Vec<PathBuf>> {
    let pattern = HierarchyPattern::parse_with_separator(pattern_str, separator)?;
    let pattern = if ignore_case {
        pattern.case_insensitive()
    } else {
        pattern
    };

    // A marked query can cross lanes with different separators. Discover candidates
    // once, then match the pattern in the same interpretation as the marker.
    let all_names = HierarchyPattern::parse("**")?;
    let discovery = if marker.is_some() {
        &all_names
    } else {
        &pattern
    };
    let mut all_files = match input {
        FileInput::Stdin => {
            main_command_files_stdin::collect_files_from_stdin(dir, discovery, ext)?
        }
        FileInput::Paths(paths) => {
            main_command_files_stdin::filter_paths(paths.to_vec(), discovery, ext)
        }
        FileInput::Directory => {
            let mut options = SearchOptions {
                root: dir.to_path_buf(),
                case_insensitive: ignore_case,
                max_depth,
                ..Default::default()
            };
            if let Some(ext_str) = ext {
                options.extensions = ext_str.split(',').map(|s| s.trim().to_string()).collect();
            }
            FileSearcher::new(options).find(discovery)
        }
    };

    if let Some(marker) = marker {
        let patterns: std::collections::BTreeMap<_, _> = marker
            .separators()
            .map(|sep| {
                let mut lane_pattern = pattern.clone().with_separator(sep);
                if sep != separator {
                    lane_pattern.raw = pattern.raw.replace(separator, &sep.to_string());
                }
                (sep, lane_pattern)
            })
            .collect();
        let base_depth = pattern.raw.matches(separator).count();
        all_files.retain(|path| {
            let sep = marker.separator(path.parent().unwrap_or(dir), separator);
            if !marker.matches(path, sep) {
                return false;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                return false;
            };
            let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
            stem.matches(sep).count().saturating_sub(base_depth) >= min_depth
                && patterns[&sep].matches(&HierarchicalName::with_separator(stem, sep))
        });
        return Ok(all_files);
    }
    Ok(filter_by_min_depth(all_files, &pattern, min_depth))
}

fn execute_single_separator(
    pattern: String,
    dir: PathBuf,
    ext: Option<String>,
    ignore_case: bool,
    min_depth: usize,
    max_depth: Option<usize>,
    count_only: bool,
    stdin: bool,
    separator: char,
    json: bool,
    color: bool,
    marker: Option<&MarkerFilter>,
) -> anyhow::Result<()> {
    validate_depth(min_depth, max_depth)?;
    let files = find_files_for_separator(
        &pattern,
        &dir,
        ext.as_deref(),
        ignore_case,
        min_depth,
        max_depth,
        FileInput::legacy(stdin),
        separator,
        marker,
    )?;

    if count_only {
        println!("{} files", files.len());
    } else if json {
        let output = JsonFormatter::format_file_list(&files);
        println!("{}", output);
    } else {
        let mut formatter = TerminalFormatter::new(color);
        formatter.print_file_list(&files);
    }

    if files.is_empty() {
        process::exit(1);
    }

    Ok(())
}

fn filter_by_min_depth(
    files: Vec<PathBuf>,
    pattern: &HierarchyPattern,
    min_depth: usize,
) -> Vec<PathBuf> {
    let base_depth = pattern.raw.matches(pattern.separator).count();

    files
        .into_iter()
        .filter(|path| {
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                let hier_name = filename
                    .rsplit_once('.')
                    .map(|(name, _)| name)
                    .unwrap_or(filename);
                let file_depth = hier_name.matches(pattern.separator).count();
                let relative_depth = file_depth.saturating_sub(base_depth);
                relative_depth >= min_depth
            } else {
                false
            }
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_stream_validates_before_writing_any_records() {
        for invalid in ["z\nnewline.md", "z.md ", "z\rreturn.md"] {
            let mut output = Vec::new();
            let paths = vec![PathBuf::from("a good.md"), PathBuf::from(invalid)];
            assert!(write_paths(paths, &mut output).is_err());
            assert!(output.is_empty());
        }
    }

    use recur::parser::{HierarchicalName, HierarchyPattern};

    #[test]
    fn filter_by_min_depth_respects_relative_depth() {
        let pattern = HierarchyPattern::parse("main.**").unwrap();
        let files = vec![
            PathBuf::from("main.rs"),
            PathBuf::from("main.command.rs"),
            PathBuf::from("main.command.files.rs"),
        ];

        let filtered = filter_by_min_depth(files, &pattern, 1);
        assert_eq!(filtered.len(), 1);
        assert!(filtered
            .iter()
            .any(|p| p.ends_with("main.command.files.rs")));
    }
}
