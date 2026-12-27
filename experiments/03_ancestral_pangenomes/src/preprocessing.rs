/// Clean weighted adjacency graphs.
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::{fs, io};

use indicatif::{ProgressBar, ProgressStyle};

use crate::configs::ExperimentConfig;
use crate::error::PipelineError;

use panhuihuitla_core::datastructures::adjacency_graph::combine_genomes_to_graph;
use panhuihuitla_core::io::adjacency_graph::write_adjacency_graph;
use panhuihuitla_core::io::unimog::reader::read_unimog_file_once_per_genome;

fn preprocessing_error(context: impl Display, error: impl Display) -> PipelineError {
    PipelineError::Preprocessing(format!("{context}: {error}"))
}

/// Preprocess all input UNIMOG files for every configured window size.
pub fn run(config: &ExperimentConfig, project_root: &Path) -> Result<(), PipelineError> {
    // Resolve input and output directories relative to the repository root.
    let input_dir = project_root.join(&config.inputs.directory);
    let output_dir = project_root.join(&config.preprocessing.directory);

    println!("\n=== Step 1: Preprocessing ===");
    println!("Input directory: {}", input_dir.display());
    println!("Output directory: {}", output_dir.display());
    println!("Window sizes: {:?}", config.adjacency.window_sizes);

    // Discover all input files once.
    let input_files = find_unimog_files(&input_dir).map_err(|error| {
        preprocessing_error(
            format!("Could not discover UNIMOG files in {}", input_dir.display()),
            error,
        )
    })?;

    if input_files.is_empty() {
        return Err(PipelineError::Preprocessing(format!(
            "No UNIMOG files found in {}",
            input_dir.display()
        )));
    }

    // Process every configured window size.
    for window_size in &config.adjacency.window_sizes {
        println!("\nProcessing window size: {window_size}");

        // Create a separate output directory for this window size.
        let window_output_dir = output_dir.join(format!("window_{window_size}"));

        fs::create_dir_all(&window_output_dir).map_err(|error| {
            preprocessing_error(
                format!(
                    "Could not create output directory {}",
                    window_output_dir.display()
                ),
                error,
            )
        })?;

        for input_path in &input_files {
            let organism = extract_organism_name(input_path).map_err(|error| {
                preprocessing_error(
                    format!(
                        "Could not extract organism name from {}",
                        input_path.display()
                    ),
                    error,
                )
            })?;

            println!("  Processing: {organism}");

            // Parse the UNIMOG file using the current window size.
            let genomes =
                read_unimog_file_once_per_genome(input_path, *window_size).map_err(|error| {
                    preprocessing_error(format!("Could not parse {}", input_path.display()), error)
                })?;

            if genomes.is_empty() {
                return Err(PipelineError::Preprocessing(format!(
                    "No genomes found in {}",
                    input_path.display()
                )));
            }

            // Combine all genome adjacency graphs into one graph.
            let combined_graph = combine_genomes_to_graph(&genomes);

            if combined_graph.is_empty() {
                return Err(PipelineError::Preprocessing(format!(
                    "Empty adjacency graph for organism {organism}, \
                     window size {window_size}"
                )));
            }

            // Write the combined graph to its organism-specific CSV.
            let output_path = window_output_dir.join(format!("{organism}.csv"));

            write_adjacency_graph(&output_path, &combined_graph).map_err(|error| {
                preprocessing_error(
                    format!(
                        "Could not write adjacency graph to {}",
                        output_path.display()
                    ),
                    error,
                )
            })?;

            println!("    Saved: {}", output_path.display());
        }
    }

    println!("\nPreprocessing completed successfully.");

    Ok(())
}

fn find_unimog_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();

        if !path.is_file() {
            continue;
        }

        if let Some(filename) = path.file_name().and_then(|name| name.to_str()) {
            let filename_lower = filename.to_ascii_lowercase();

            if filename_lower.ends_with(".unimog") || filename_lower.ends_with(".unimog.txt") {
                files.push(path);
            }
        }
    }

    files.sort();
    Ok(files)
}

/// Extracts the organism name from a supported UNIMOG filename.
fn extract_organism_name(path: &Path) -> Result<String, io::Error> {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid input filename: {}", path.display()),
            )
        })?;

    let filename_lower = filename.to_ascii_lowercase();

    let suffix = if filename_lower.ends_with(".unimog.txt") {
        ".unimog.txt"
    } else if filename_lower.ends_with(".unimog") {
        ".unimog"
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Unsupported UNIMOG filename: {filename}"),
        ));
    };

    Ok(filename[..filename.len() - suffix.len()].to_string())
}
