use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn cargo_bin() -> String {
    env!("CARGO_BIN_EXE_bionic-reader").to_string()
}

fn run_bionic_reader(args: &[&str]) -> std::process::Output {
    Command::new(cargo_bin())
        .args(args)
        .output()
        .expect("Failed to execute command")
}

/// Create a temporary copy of a fixture for isolated testing.
fn temp_fixture(name: &str, test_name: &str) -> PathBuf {
    let src = format!("tests/fixtures/{}.md", name);
    let dst = format!("tests/fixtures/{}_{}.md", name, test_name);
    fs::copy(&src, &dst).expect("Failed to copy fixture");
    PathBuf::from(dst)
}

/// Get the expected output path for a temp fixture.
fn output_path(input: &PathBuf) -> PathBuf {
    let stem = input.file_stem().unwrap().to_str().unwrap();
    input.with_file_name(format!("{}_br.html", stem))
}

/// Cleanup a temp fixture and its output.
fn cleanup(input: &PathBuf) {
    let _ = fs::remove_file(input);
    let _ = fs::remove_file(output_path(input));
}

#[test]
fn test_simple_document() {
    let input = temp_fixture("simple", "simple_doc");
    let output = output_path(&input);

    let result = run_bionic_reader(&[input.to_str().unwrap()]);

    assert!(result.status.success(), "Command failed: {:?}", result);
    assert!(result.stdout.is_empty(), "Should be silent on success");

    // Verify output file was created
    assert!(
        fs::metadata(&output).is_ok(),
        "Output file should be created"
    );

    let content = fs::read_to_string(&output).expect("Should read output");

    // Check basic structure
    assert!(content.contains("<!DOCTYPE html>"));
    assert!(content.contains("bionic-bold"));
    assert!(content.contains("rsvp-trigger"));
    assert!(content.contains("rsvp-modal"));

    // Check acronyms are styled
    assert!(content.contains("bionic-acronym"));

    // Clean up
    cleanup(&input);
}

#[test]
fn test_code_not_transformed() {
    let input = temp_fixture("code_blocks", "code_test");
    let output = output_path(&input);

    let result = run_bionic_reader(&[input.to_str().unwrap()]);
    assert!(result.status.success());

    let content = fs::read_to_string(&output).expect("Should read output");

    // Code blocks should not have bionic formatting
    assert!(content.contains("<pre><code"));
    assert!(content.contains("println!"));

    // Inline code should not be transformed
    assert!(content.contains("<code>let x = 42;</code>"));

    // Clean up
    cleanup(&input);
}

#[test]
fn test_edge_cases() {
    let input = temp_fixture("edge_cases", "edge_test");
    let output = output_path(&input);

    let result = run_bionic_reader(&[input.to_str().unwrap()]);
    assert!(result.status.success());

    let content = fs::read_to_string(&output).expect("Should read output");

    // Unicode should be preserved (note: text may be split by bionic tags)
    assert!(content.contains("afé"), "Should contain 'afé' from café");
    assert!(content.contains("ïve"), "Should contain 'ïve' from naïve");
    assert!(content.contains("日本"), "Should contain Japanese characters");
    assert!(content.contains("🎉"), "Should contain emoji");

    // Contractions should work (note: may be split)
    assert!(content.contains("n't"), "Should contain contraction ending");

    // Clean up
    cleanup(&input);
}

#[test]
fn test_empty_file() {
    let input = temp_fixture("empty", "empty_test");
    let output = output_path(&input);

    let result = run_bionic_reader(&[input.to_str().unwrap()]);
    assert!(result.status.success());

    let content = fs::read_to_string(&output).expect("Should read output");

    // Should still produce valid HTML
    assert!(content.contains("<!DOCTYPE html>"));

    // Clean up
    cleanup(&input);
}

#[test]
fn test_file_not_found() {
    let result = run_bionic_reader(&["nonexistent.md"]);

    assert!(!result.status.success());
    assert_eq!(result.status.code(), Some(1));

    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("File not found"));
}

#[test]
fn test_no_args() {
    let result = run_bionic_reader(&[]);

    assert!(!result.status.success());
    assert_eq!(result.status.code(), Some(1));

    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("No input files"));
}

#[test]
fn test_multiple_files() {
    let input1 = temp_fixture("simple", "multi1");
    let input2 = temp_fixture("code_blocks", "multi2");
    let output1 = output_path(&input1);
    let output2 = output_path(&input2);

    let result = run_bionic_reader(&[input1.to_str().unwrap(), input2.to_str().unwrap()]);
    assert!(result.status.success());

    // Both outputs should exist
    assert!(fs::metadata(&output1).is_ok());
    assert!(fs::metadata(&output2).is_ok());

    // Clean up
    cleanup(&input1);
    cleanup(&input2);
}
