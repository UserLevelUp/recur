//! Stdin helpers for the files command.
//!
//! This module maps to hierarchical name: main.command.files.stdin

use recur::parser::HierarchyPattern;
use recur::r#trait::{read_resolved_paths_from_stdin, StdinCapable};
use std::path::{Path, PathBuf};

struct FilesStdin;

impl StdinCapable for FilesStdin {}

/// Collect and filter stdin file paths for the files command.
pub fn collect_files_from_stdin(
    root: &Path,
    pattern: &HierarchyPattern,
    ext: Option<&str>,
) -> anyhow::Result<Vec<PathBuf>> {
    let stdin_paths = read_resolved_paths_from_stdin(root)?;
    Ok(filter_paths(stdin_paths, pattern, ext))
}

pub(crate) fn filter_paths(
    paths: Vec<PathBuf>,
    pattern: &HierarchyPattern,
    ext: Option<&str>,
) -> Vec<PathBuf> {
    let extensions = ext.map(parse_extensions);
    FilesStdin::filter_stdin_paths(paths, pattern, extensions.as_deref())
}

fn parse_extensions(ext: &str) -> Vec<String> {
    ext.split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_extensions_trims_and_skips_empty() {
        let parsed = parse_extensions("rs, md, ,toml");
        assert_eq!(parsed, vec!["rs", "md", "toml"]);
    }
}
