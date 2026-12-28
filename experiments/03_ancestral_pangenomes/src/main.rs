/// Application entry point:
///  Responsibility: Start the application and handle its execution.
use std::path::PathBuf;
use std::process::ExitCode;

use ancestral_pangenomes::configs::ExperimentConfig;
use ancestral_pangenomes::pipeline;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Pipeline failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Resolve paths relative to the repository root.
    let experiment_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let project_root = experiment_dir.join("../..");

    // Load experiment configuration.
    let config_path = experiment_dir.join("configs").join("experiment.toml");

    let config = ExperimentConfig::load(config_path)?;

    println!("Experiment: {}", config.experiment.name);
    println!("Description: {}", config.experiment.description);

    // Run the experiment pipeline.
    pipeline::run(&config, &project_root)?;

    Ok(())
}
