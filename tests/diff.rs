use diffstat::{diff_files, diff_stats, DiffError, DiffStats};
use std::fs;
use std::path::PathBuf;

#[test]
fn identical_files_have_no_changes() {
    let stats = diff_stats("same\nline\n", "same\nline\n");
    assert_eq!(stats, DiffStats { added: 0, removed: 0, unchanged: 2 });
}

#[test]
fn new_file_adds_lines() {
    let stats = diff_stats("a\n", "a\nb\nc\n");
    assert_eq!(stats.added, 2);
    assert_eq!(stats.removed, 0);
    assert_eq!(stats.unchanged, 1);
}

#[test]
fn removed_lines_are_counted() {
    let stats = diff_stats("keep\ndrop\n", "keep\n");
    assert_eq!(stats.added, 0);
    assert_eq!(stats.removed, 1);
    assert_eq!(stats.unchanged, 1);
}

#[test]
fn changed_line_is_added_and_removed() {
    let stats = diff_stats("old\n", "new\n");
    assert_eq!(stats, DiffStats { added: 1, removed: 1, unchanged: 0 });
}

#[test]
fn blank_lines_are_compared_as_lines() {
    let stats = diff_stats("a\n\nb\n", "a\nb\n");
    assert_eq!(stats.removed, 1);
    assert_eq!(stats.added, 0);
}

#[test]
fn missing_file_returns_read_error() {
    let path = temp_path("missing");
    let _ = fs::remove_file(&path);
    let error = diff_files(&path, &path).unwrap_err();
    match error {
        DiffError::ReadFile { path: reported, .. } => {
            assert!(reported.contains("missing"));
        }
        DiffError::EmptyPath => panic!("expected a read error"),
    }
}

#[test]
fn empty_path_is_rejected() {
    let error = diff_files("", "missing").unwrap_err();
    assert!(matches!(error, DiffError::EmptyPath));
}

fn temp_path(label: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("dstat-{}-{}-{}", std::process::id(), label, stamp))
}
