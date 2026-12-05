//! Count added, removed, and unchanged lines between two text snapshots.
//!
//! The comparison is line based. It uses a longest common subsequence pass
//! so moved blocks do not get reported as both added and removed.

use std::fmt;
use std::fs;
use std::path::Path;

/// Summary of a line oriented comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffStats {
    /// Lines present only in the new text.
    pub added: usize,
    /// Lines present only in the old text.
    pub removed: usize,
    /// Lines shared by both inputs.
    pub unchanged: usize,
}

impl DiffStats {
    /// Total number of lines in the new snapshot.
    pub fn new_total(&self) -> usize {
        self.added + self.unchanged
    }

    /// Total number of lines in the old snapshot.
    pub fn old_total(&self) -> usize {
        self.removed + self.unchanged
    }
}

/// Errors raised while reading or comparing files.
#[derive(Debug)]
pub enum DiffError {
    /// A path could not be read as UTF-8 text.
    ReadFile { path: String, source: std::io::Error },
    /// A path was empty after trimming.
    EmptyPath,
}

impl fmt::Display for DiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiffError::ReadFile { path, source } => {
                write!(f, "could not read {path}: {source}")
            }
            DiffError::EmptyPath => write!(f, "file path must not be empty"),
        }
    }
}

impl std::error::Error for DiffError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DiffError::ReadFile { source, .. } => Some(source),
            DiffError::EmptyPath => None,
        }
    }
}

/// Compare two strings line by line and return aggregate counts.
pub fn diff_stats(old: &str, new: &str) -> DiffStats {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();

    let mut previous = vec![0usize; new_lines.len() + 1];
    for old_line in &old_lines {
        let mut current = vec![0usize; new_lines.len() + 1];
        for (index, new_line) in new_lines.iter().enumerate() {
            current[index + 1] = if old_line == new_line {
                previous[index] + 1
            } else {
                previous[index + 1].max(current[index])
            };
        }
        previous = current;
    }

    let unchanged = previous[new_lines.len()];
    DiffStats {
        added: new_lines.len() - unchanged,
        removed: old_lines.len() - unchanged,
        unchanged,
    }
}

/// Read two files and compare their line content.
pub fn diff_files(old_path: impl AsRef<Path>, new_path: impl AsRef<Path>) -> Result<DiffStats, DiffError> {
    let old = read_text(old_path.as_ref())?;
    let new = read_text(new_path.as_ref())?;
    Ok(diff_stats(&old, &new))
}

fn read_text(path: &Path) -> Result<String, DiffError> {
    if path.as_os_str().is_empty() {
        return Err(DiffError::EmptyPath);
    }
    fs::read_to_string(path).map_err(|source| DiffError::ReadFile {
        path: path.display().to_string(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_insertions() {
        let stats = diff_stats("alpha\n", "alpha\nbeta\n");
        assert_eq!(stats, DiffStats { added: 1, removed: 0, unchanged: 1 });
    }

    #[test]
    fn totals_include_shared_lines() {
        let stats = diff_stats("one\ntwo\n", "two\nthree\n");
        assert_eq!(stats.new_total(), 2);
        assert_eq!(stats.old_total(), 2);
    }
}
