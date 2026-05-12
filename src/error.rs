use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during bionic-reader operation.
#[derive(Error, Debug)]
pub enum BionicError {
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Failed to read file '{path}': {source}")]
    ReadError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to write file '{path}': {source}")]
    WriteError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Invalid config file: {0}")]
    ConfigParseError(String),

    #[error("Failed to create config file: {0}")]
    ConfigCreateError(#[source] std::io::Error),

    #[error("No input files provided. Usage: bionic-reader <file1.md> [file2.md] ...")]
    NoInputFiles,

    #[error("Invalid bold ratio '{0}': must be between 0.0 and 1.0")]
    InvalidBoldRatio(f32),

    #[error("Invalid WPM '{0}': must be a positive integer")]
    InvalidWpm(u32),
}

pub type Result<T> = std::result::Result<T, BionicError>;
