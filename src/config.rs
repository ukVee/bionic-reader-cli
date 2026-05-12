use crate::error::{BionicError, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

const CONFIG_FILENAME: &str = ".bionic-reader.toml";

const DEFAULT_CONFIG_CONTENT: &str = r#"# bionic-reader configuration
# Uncomment and modify values to override defaults

# Ratio of word to bold (0.0 - 1.0)
# bold_ratio = 0.4

# Default RSVP speed in words per minute
# wpm = 500

# Enable Ollama integration for enhanced features
# ollama_enabled = false

# Ollama API endpoint
# ollama_endpoint = "http://localhost:11434"

# Ollama model to use
# ollama_model = "mistral"
"#;

/// Raw config as parsed from TOML file.
#[derive(Debug, Deserialize, Default)]
struct RawConfig {
    bold_ratio: Option<f32>,
    wpm: Option<u32>,
    ollama_enabled: Option<bool>,
    ollama_endpoint: Option<String>,
    ollama_model: Option<String>,
}

/// Application configuration with all defaults applied.
#[derive(Debug, Clone)]
pub struct Config {
    pub bold_ratio: f32,
    pub wpm: u32,
    pub ollama_enabled: bool,
    pub ollama_endpoint: String,
    pub ollama_model: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bold_ratio: 0.4,
            wpm: 500,
            ollama_enabled: false,
            ollama_endpoint: String::from("http://localhost:11434"),
            ollama_model: String::from("mistral"),
        }
    }
}

impl Config {
    /// Load configuration from the working directory.
    /// Creates a default config file if none exists.
    pub fn load() -> Result<Self> {
        let config_path = Path::new(CONFIG_FILENAME);

        if !config_path.exists() {
            // Create default config file
            fs::write(config_path, DEFAULT_CONFIG_CONTENT)
                .map_err(BionicError::ConfigCreateError)?;
            return Ok(Self::default());
        }

        let content = fs::read_to_string(config_path)
            .map_err(|e| BionicError::ConfigParseError(e.to_string()))?;

        let raw: RawConfig = toml::from_str(&content)
            .map_err(|e| BionicError::ConfigParseError(e.to_string()))?;

        let config = Self::from_raw(raw)?;
        config.validate()?;

        Ok(config)
    }

    fn from_raw(raw: RawConfig) -> Result<Self> {
        let defaults = Self::default();

        Ok(Self {
            bold_ratio: raw.bold_ratio.unwrap_or(defaults.bold_ratio),
            wpm: raw.wpm.unwrap_or(defaults.wpm),
            ollama_enabled: raw.ollama_enabled.unwrap_or(defaults.ollama_enabled),
            ollama_endpoint: raw.ollama_endpoint.unwrap_or(defaults.ollama_endpoint),
            ollama_model: raw.ollama_model.unwrap_or(defaults.ollama_model),
        })
    }

    fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.bold_ratio) {
            return Err(BionicError::InvalidBoldRatio(self.bold_ratio));
        }

        if self.wpm == 0 {
            return Err(BionicError::InvalidWpm(self.wpm));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!((config.bold_ratio - 0.4).abs() < f32::EPSILON);
        assert_eq!(config.wpm, 500);
        assert!(!config.ollama_enabled);
        assert_eq!(config.ollama_endpoint, "http://localhost:11434");
        assert_eq!(config.ollama_model, "mistral");
    }

    #[test]
    fn test_from_raw_with_defaults() {
        let raw = RawConfig::default();
        let config = Config::from_raw(raw).unwrap();
        assert!((config.bold_ratio - 0.4).abs() < f32::EPSILON);
    }

    #[test]
    fn test_from_raw_with_overrides() {
        let raw = RawConfig {
            bold_ratio: Some(0.5),
            wpm: Some(300),
            ollama_enabled: Some(true),
            ollama_endpoint: Some("http://custom:1234".to_string()),
            ollama_model: Some("llama2".to_string()),
        };
        let config = Config::from_raw(raw).unwrap();
        assert!((config.bold_ratio - 0.5).abs() < f32::EPSILON);
        assert_eq!(config.wpm, 300);
        assert!(config.ollama_enabled);
        assert_eq!(config.ollama_endpoint, "http://custom:1234");
        assert_eq!(config.ollama_model, "llama2");
    }

    #[test]
    fn test_validate_invalid_bold_ratio() {
        let config = Config {
            bold_ratio: 1.5,
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_zero_wpm() {
        let config = Config {
            wpm: 0,
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }
}
