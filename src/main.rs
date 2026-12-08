use std::env;
use std::fmt;
use std::process::ExitCode;

use diffstat::{diff_files, DiffError, DiffStats};

const USAGE: &str = "usage: dstat <old-file> <new-file>\n\nPrint added and removed line counts between two text files.";

#[derive(Debug)]
enum AppError {
    Usage,
    Diff(DiffError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Usage => write!(f, "{USAGE}"),
            AppError::Diff(error) => write!(f, "{error}"),
        }
    }
}

fn run(args: &[String]) -> Result<DiffStats, AppError> {
    if args.len() != 2 {
        return Err(AppError::Usage);
    }
    diff_files(&args[0], &args[1]).map_err(AppError::Diff)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(stats) => {
            println!(
                "+{} -{} (unchanged {})",
                stats.added, stats.removed, stats.unchanged
            );
            ExitCode::SUCCESS
        }
        Err(AppError::Usage) => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Err(AppError::Diff(error)) => {
            eprintln!("dstat: {error}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_needs_two_paths() {
        let error = run(&[]).unwrap_err();
        assert!(matches!(error, AppError::Usage));
    }

    #[test]
    fn usage_rejects_extra_paths() {
        let args = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let error = run(&args).unwrap_err();
        assert!(matches!(error, AppError::Usage));
    }
}
