use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

/// Complete configuration for the ancestral pangenome experiment.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentConfig {
    pub experiment: ExperimentInfo,
    pub inputs: InputConfig,
    pub tree: DirectoryConfig,
    pub adjacency: AdjacencyConfig,
    pub output: DirectoryConfig,
    pub preprocessing: DirectoryConfig,
    pub peeling: DirectoryConfig,
    pub multiplicities: DirectoryConfig,
    pub steinerization: DirectoryConfig,
    pub analysis: AnalysisConfig,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentInfo {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputConfig {
    pub directory: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdjacencyConfig {
    pub window_sizes: Vec<usize>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectoryConfig {
    pub directory: PathBuf,
}

/// Errors that can occur while loading or validating the experiment config.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Could not read configuration file '{path}': {source}")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Could not parse configuration file '{path}': {source}")]
    ParseFile {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },

    #[error("Invalid configuration: {0}")]
    Invalid(String),
}

impl ExperimentConfig {
    /// Load and validate an experiment configuration from a TOML file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();

        // Read the file.
        let contents = fs::read_to_string(path).map_err(|source| ConfigError::ReadFile {
            path: path.to_path_buf(),
            source,
        })?;

        // Deserialize the TOML contents.
        let config: Self = toml::from_str(&contents).map_err(|source| ConfigError::ParseFile {
            path: path.to_path_buf(),
            source,
        })?;

        // Validate the resulting configuration.
        config.validate()?;

        Ok(config)
    }

    /// Check that the configuration contains valid values.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.experiment.name.trim().is_empty() {
            return Err(ConfigError::Invalid(
                "experiment name cannot be empty".to_string(),
            ));
        }

        if self.adjacency.window_sizes.is_empty() {
            return Err(ConfigError::Invalid(
                "at least one adjacency window size must be specified".to_string(),
            ));
        }

        if self.adjacency.window_sizes.contains(&0) {
            return Err(ConfigError::Invalid(
                "adjacency window sizes must be greater than zero".to_string(),
            ));
        }

        if self.tree.directory.as_os_str().is_empty() {
            return Err(ConfigError::Invalid(
                "tree directory cannot be empty".to_string(),
            ));
        }

        Ok(())
    }
}
