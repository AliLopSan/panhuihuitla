
mod configs;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use configs::load_config;

use panhuihuitla_core::datastructures::adjacency_graph::operations::combine_genomes_to_graph;
use panhuihuitla_core::io::adjacency_graph::write_adjacency_graph;
use panhuihuitla_core::io::unimog::reader::read_unimog_file;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Resolve paths relative to the repository root.
    let experiment_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let project_root = experiment_dir.join("../..");

    let config_path = experiment_dir
        .join("configs")
        .join("experiments.toml");

    let config = load_config(config_path)?;

    let input_dir = project_root.join(&config.inputs.directory);
    let output_dir = project_root
        .join(&config.output.directory)
        .join("adjacency_graphs");

    println!("Experiment: {}", config.experiment.name);
    println!("Description: {}", config.experiment.description);
    println!("Input directory: {}", input_dir.display());
    println!("Window sizes: {:?}", config.adjacency.window_sizes);
    println!("Output directory: {}", output_dir.display());

    // Discover all input files once.
    let input_files = find_unimog_files(&input_dir)?;

    if input_files.is_empty() {
        return Err(format!(
            "No UNIMOG files found in {}",
            input_dir.display()
        ).into());
    }

    println!("Found {} UNIMOG files.", input_files.len());

    // Process every configured window size.
    for window_size in &config.adjacency.window_sizes {
        println!("\nProcessing window size: {window_size}");

        // Create a separate output directory for this window size.
        let window_output_dir = output_dir.join(format!("window_{window_size}"));
        fs::create_dir_all(&window_output_dir)?;

        for input_path in &input_files {
            let organism = extract_organism_name(input_path)?;

            println!("  Processing: {organism}");

            // Parse the UNIMOG file using the current window size.
            let genomes = read_unimog_file(input_path, *window_size)?;

            if genomes.is_empty() {
                return Err(format!(
                    "No genomes found in {}",
                    input_path.display()
                ).into());
            }

            // Combine all genome adjacency graphs into one graph.
            let combined_graph = combine_genomes_to_graph(&genomes);

            if combined_graph.is_empty() {
                return Err(format!(
                    "Empty adjacency graph for organism {organism}, window size {window_size}"
                ).into());
            }

            // Write the combined graph to its organism-specific CSV.
            let output_path = window_output_dir.join(format!("{organism}.csv"));

            write_adjacency_graph(&output_path, &combined_graph)?;

            println!("    Saved: {}", output_path.display());
        }
    }

    println!("\nExperiment completed successfully.");

    Ok(())
}

/// Finds all supported UNIMOG files directly inside a directory.
fn find_unimog_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();

        if !path.is_file() {
            continue;
        }

        if let Some(filename) = path.file_name().and_then(|name| name.to_str()) {
            let filename_lower = filename.to_ascii_lowercase();

            if filename_lower.ends_with(".unimog")
                || filename_lower.ends_with(".unimog.txt")
            {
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

