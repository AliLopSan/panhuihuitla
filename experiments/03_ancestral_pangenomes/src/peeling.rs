use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};

use panhuihuitla_core::io::adjacency_graph::read_adjacency_graph;
use panhuihuitla_core::io::unimog::writer::write_unimog_file;
use panhuihuitla_core::peeling::pipeline::run_mst_inference;
use panhuihuitla_core::tools::id_pool::GlobalIDPool;

use crate::configs::ExperimentConfig;
use crate::error::PipelineError;
use crate::steinerization::{
    extract_window_size, find_adjacency_graph_files, find_window_directories,
};

/// Creates a contextual error for the peeling step.
fn peeling_error(context: impl Display, error: impl Display) -> PipelineError {
    PipelineError::Peeling(format!("{context}: {error}"))
}

/// Extracts the organism or ancestor name from a CSV filename.
fn extract_organism_name(path: &Path) -> Result<String, String> {
    let name = path
        .file_stem()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| format!("Invalid graph filename: {}", path.display()))?;

    Ok(name.to_owned())
}

/// Runs MST inference on one weighted adjacency graph.
fn process_adjacency_graph(
    input_path: &Path,
    output_dir: &Path,
    window_size: usize,
    id_pool: &mut GlobalIDPool,
) -> Result<(), PipelineError> {
    let organism = extract_organism_name(input_path)
        .map_err(|error| peeling_error("Invalid adjacency filename", error))?;

    // 1. Load the weighted adjacency graph.
    let graph = read_adjacency_graph(input_path).map_err(|error| {
        peeling_error(
            format!("Could not read adjacency graph {}", input_path.display()),
            error,
        )
    })?;

    if graph.is_empty() {
        return Err(peeling_error("Empty adjacency graph", input_path.display()));
    }

    // 2. Build a unique pangenome identifier.
    let pangenome_id = format!("{organism}_window_{window_size}");

    // 3. Run MST assignment and pangenome refinement.
    let pangenome = run_mst_inference(&graph, pangenome_id, id_pool).map_err(|error| {
        peeling_error(
            format!("MST inference failed for {organism}, window {window_size}"),
            error,
        )
    })?;

    // 4. Save the inferred pangenome.
    let output_path = output_dir.join(format!("{organism}_peeled.unimog"));

    write_unimog_file(&output_path, &pangenome).map_err(|error| {
        peeling_error(format!("Could not write {}", output_path.display()), error)
    })?;

    Ok(())
}

/// Runs MST peeling on all weighted adjacency graphs.
pub fn run(config: &ExperimentConfig, project_root: &Path) -> Result<(), PipelineError> {
    let input_dir = project_root.join(&config.multiplicities.directory);
    let output_dir = project_root.join(&config.peeling.directory);

    println!("\n=== Step 4: Peeling ===");

    // Discover all window directories.
    let window_directories = find_window_directories(&input_dir).map_err(|error| {
        peeling_error(
            format!(
                "Could not discover window directories in {}",
                input_dir.display()
            ),
            error,
        )
    })?;

    if window_directories.is_empty() {
        return Err(peeling_error(
            "No window directories found",
            input_dir.display(),
        ));
    }

    // One global ID pool shared by every graph and every window.
    let mut id_pool = GlobalIDPool::new(0);

    // Process each window independently.
    for window_dir in window_directories {
        let window_size = extract_window_size(&window_dir)
            .map_err(|error| peeling_error("Invalid window directory", error))?;

        println!("\nProcessing window size {window_size}...");

        let window_output_dir = output_dir.join(format!("window_{window_size}"));

        fs::create_dir_all(&window_output_dir).map_err(|error| {
            peeling_error(
                format!(
                    "Could not create output directory {}",
                    window_output_dir.display()
                ),
                error,
            )
        })?;

        // Discover all leaf and ancestral adjacency graphs.
        let graph_files = find_adjacency_graph_files(&window_dir).map_err(|error| {
            peeling_error(
                format!(
                    "Could not discover adjacency graphs in {}",
                    window_dir.display()
                ),
                error,
            )
        })?;

        if graph_files.is_empty() {
            return Err(peeling_error(
                "No adjacency graphs found",
                window_dir.display(),
            ));
        }

        let progress = ProgressBar::new(graph_files.len() as u64);

        let style = ProgressStyle::with_template(
            "[{bar:40.cyan/blue}] {pos}/{len} {spinner:.green} {msg} ({elapsed_precise})",
        )
        .map_err(|error| peeling_error("Invalid progress bar template", error))?
        .progress_chars("##-");

        progress.set_style(style);
        progress.enable_steady_tick(Duration::from_millis(100));

        for graph_file in graph_files {
            let organism = extract_organism_name(&graph_file)
                .map_err(|error| peeling_error("Invalid adjacency filename", error))?;

            progress.set_message(organism);

            process_adjacency_graph(&graph_file, &window_output_dir, window_size, &mut id_pool)?;

            progress.inc(1);
        }

        progress.finish_with_message("Completed");
    }

    println!("\nPeeling completed successfully.");
    println!(":D Done!!");

    Ok(())
}
