mod config;
mod error;
mod html;
mod parser;
mod transform;

use crate::config::Config;
use crate::error::{BionicError, Result};
use crate::html::render_document;
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    // Collect input files from arguments
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        return Err(BionicError::NoInputFiles);
    }

    // Load configuration (creates default if missing)
    let config = Config::load()?;

    // Reassemble paths that may have been split by shell on spaces
    let file_paths = reassemble_paths(&args);

    // Process each file
    for input_path in &file_paths {
        process_file(input_path, &config)?;
    }

    Ok(())
}

/// Reassemble file paths that were split by the shell due to spaces.
///
/// When users forget to quote paths with spaces, the shell splits them into
/// multiple arguments. This function tries to rejoin them by checking if
/// concatenated arguments form valid file paths.
fn reassemble_paths(args: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    let mut i = 0;

    while i < args.len() {
        let mut path = args[i].clone();

        // If this path exists as-is, use it directly
        if Path::new(&path).exists() {
            result.push(path);
            i += 1;
            continue;
        }

        // Try joining with subsequent arguments to form a valid path
        let mut j = i + 1;
        let mut found = false;
        while j < args.len() {
            // Don't consume arguments that already exist as standalone files
            if Path::new(&args[j]).exists() {
                break;
            }
            path = format!("{} {}", path, args[j]);
            if Path::new(&path).exists() {
                eprintln!("Note: Reassembled path from arguments: \"{path}\"");
                result.push(path);
                i = j + 1;
                found = true;
                break;
            }
            j += 1;
        }

        // If we didn't find a valid path by joining, use the original argument
        // (it will fail later with a proper error message)
        if !found {
            result.push(args[i].clone());
            i += 1;
        }
    }

    result
}

fn process_file(input_path: &str, config: &Config) -> Result<()> {
    let path = Path::new(input_path);

    // Check file exists
    if !path.exists() {
        return Err(BionicError::FileNotFound(path.to_path_buf()));
    }

    // Read input file
    let content = fs::read_to_string(path).map_err(|e| BionicError::ReadError {
        path: path.to_path_buf(),
        source: e,
    })?;

    // Determine title from filename
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled");

    // Render to HTML
    let html = render_document(&content, title, config);

    // Determine output path: same directory, _br.html suffix
    let output_path = generate_output_path(path);

    // Write output file
    fs::write(&output_path, html).map_err(|e| BionicError::WriteError {
        path: output_path.clone(),
        source: e,
    })?;

    Ok(())
}

/// Generate output path from input path.
/// Example: /path/to/file.md -> /path/to/file_br.html
fn generate_output_path(input: &Path) -> std::path::PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let parent = input.parent().unwrap_or(Path::new("."));

    parent.join(format!("{stem}_br.html"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_generate_output_path() {
        assert_eq!(
            generate_output_path(Path::new("test.md")),
            PathBuf::from("test_br.html")
        );

        assert_eq!(
            generate_output_path(Path::new("/path/to/file.md")),
            PathBuf::from("/path/to/file_br.html")
        );

        assert_eq!(
            generate_output_path(Path::new("document.markdown")),
            PathBuf::from("document_br.html")
        );
    }

    #[test]
    fn test_reassemble_paths_single_valid() {
        // Single valid path should pass through unchanged
        let args = vec!["tests/fixtures/simple.md".to_string()];
        let result = reassemble_paths(&args);
        assert_eq!(result, vec!["tests/fixtures/simple.md"]);
    }

    #[test]
    fn test_reassemble_paths_nonexistent() {
        // Non-existent path should pass through for later error handling
        let args = vec!["nonexistent.md".to_string()];
        let result = reassemble_paths(&args);
        assert_eq!(result, vec!["nonexistent.md"]);
    }

    #[test]
    fn test_reassemble_paths_multiple_valid() {
        // Multiple valid paths should all pass through
        let args = vec![
            "tests/fixtures/simple.md".to_string(),
            "tests/fixtures/empty.md".to_string(),
        ];
        let result = reassemble_paths(&args);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_reassemble_preserves_existing_args_after_nonexistent() {
        // "bogus" doesn't exist, "tests/fixtures/simple.md" exists.
        // The function should not consume the valid file as part of reassembly.
        let args = vec![
            "bogus".to_string(),
            "tests/fixtures/simple.md".to_string(),
        ];
        let result = reassemble_paths(&args);
        assert_eq!(result.len(), 2, "Should produce 2 entries, not consume the second");
        assert_eq!(result[0], "bogus");
        assert_eq!(result[1], "tests/fixtures/simple.md");
    }
}
