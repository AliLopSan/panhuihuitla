use std::path::Path;

use crate::configs::ExperimentConfig;
use crate::error::PipelineError;
use crate::multiplicities;
use crate::preprocessing;
use crate::steinerization;

pub fn run(config: &ExperimentConfig, project_root: &Path) -> Result<(), PipelineError> {
    println!("Starting experiment: {}", config.experiment.name);

    preprocessing::run(config, project_root)?;
    steinerization::run(&config, &project_root)?;
    multiplicities::run(config, project_root)?;

    // Future steps:
    // peeling::run(config, project_root)?;

    println!("\nExperiment completed successfully.");

    Ok(())
}
