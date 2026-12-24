/// Centralized pipeline errors
/// Responsibility: Identify the errors that happen through the pipeline.
use thiserror::Error;

use crate::configs::ConfigError;

#[derive(Debug, Error)]
pub enum PipelineError {
    #[error(transparent)]
    Configuration(#[from] ConfigError),

    #[error("Preprocessing failed: {0}")]
    Preprocessing(String),

    #[error("Steinerization failed: {0}")]
    Steinerization(String),

    #[error("Multiplicity computation failed: {0}")]
    Multiplicities(String),

    #[error("MST peeling failed: {0}")]
    Peeling(String),
}
