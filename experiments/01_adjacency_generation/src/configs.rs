
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Complete configuration for the adjacency generation experiment.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentConfig {
    pub experiment: ExperimentMetadata,
    pub inputs: InputConfig,
    pub adjacency: AdjacencyConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentMetadata {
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
pub struct OutputConfig {
    pub directory: PathBuf,
}

/// Errors encountered while loading or validating the experiment configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("could not read configuration file: {0}")]
    Io(#[from] std::io::Error),

    #[error("could not parse TOML configuration: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("window_sizes cannot be empty")]
    EmptyWindowSizes,

    #[error("window size must be at least 2, received {size}")]
    InvalidWindowSize { size: usize },

    #[error("duplicate window size: {size}")]
    DuplicateWindowSize { size: usize },
}

/// Loads and validates an experiment configuration from a TOML file.
pub fn load_config<P: AsRef<Path>>(
    path: P,
) -> Result<ExperimentConfig, ConfigError> {
    let contents = fs::read_to_string(path)?;
    let config: ExperimentConfig = toml::from_str(&contents)?;

    validate_config(&config)?;

    Ok(config)
}

/// Validates the experiment parameters.
fn validate_config(config: &ExperimentConfig) -> Result<(), ConfigError> {
    let window_sizes = &config.adjacency.window_sizes;

    if window_sizes.is_empty() {
        return Err(ConfigError::EmptyWindowSizes);
    }

    let mut seen = HashSet::with_capacity(window_sizes.len());

    for &size in window_sizes {
        if size < 2 {
            return Err(ConfigError::InvalidWindowSize { size });
        }

        if !seen.insert(size) {
            return Err(ConfigError::DuplicateWindowSize { size });
        }
    }

    Ok(())
}
