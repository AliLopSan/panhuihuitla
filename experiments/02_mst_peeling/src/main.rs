
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};

use panhuihuitla_core::io::adjacency_graph::read_adjacency_graph;
use panhuihuitla_core::io::unimog::writer::write_unimog_file;
use panhuihuitla_core::peeling::pipeline::run_mst_inference;
use panhuihuitla_core::tools::id_pool::GlobalIDPool;

/// Finds all directories named window_* inside the input directory.
fn find_window_directories(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut directories = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();

        if !path.is_dir() {
            continue;
        }

        let Some(directory_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        if directory_name.starts_with("window_") {
            directories.push(path);
        }
    }

    directories.sort();
    Ok(directories)
}

/// Finds all CSV files directly inside a window directory.
fn find_adjacency_graph_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();

        if !path.is_file() {
            continue;
        }

        let is_csv = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"));

        if is_csv {
            files.push(path);
        }
    }

    files.sort();
    Ok(files)
}

/// Extracts the window size from a directory named window_N.
fn extract_window_size(path: &Path) -> Result<usize, String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid window directory: {}", path.display()))?;

    let size = name
        .strip_prefix("window_")
        .ok_or_else(|| format!("Invalid window directory name: {name}"))?
        .parse::<usize>()
        .map_err(|_| format!("Invalid window size in directory: {name}"))?;

    if size < 2 {
        return Err(format!("Window size must be at least 2, received {size}"));
    }

    Ok(size)
}

/// Extracts the organism name from a CSV filename.
fn extract_organism_name(path: &Path) -> Result<String, String> {
    let name = path
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid graph filename: {}", path.display()))?;

    if name.is_empty() {
        return Err(format!("Empty organism name in {}", path.display()));
    }

    Ok(name.to_string())
}


fn process_adjacency_graph(
    input_path: &Path,
    output_dir: &Path,
    window_size: usize,
    id_pool: &mut GlobalIDPool,
) -> Result<(), Box<dyn std::error::Error>> {
    let organism = extract_organism_name(input_path)?;

    println!("  Processing organism: {organism}");

    // 1. Load the weighted adjacency graph.
    let graph = read_adjacency_graph(input_path)?;

    if graph.is_empty() {
        return Err(format!(
            "Empty adjacency graph: {}",
            input_path.display()
        ).into());
    }

    println!("    Loaded {} weighted edges.", graph.len());

    // 2. Build a unique pangenome identifier.
    let pangenome_id = format!("{organism}_window_{window_size}");

    // 3. Run MST assignment and pangenome refinement.
    let pangenome = run_mst_inference(
        &graph,
        pangenome_id,
        id_pool,
    )
        .map_err(|error| {
            std::io::Error::other(format!(
                "MST inference failed for {organism}, window {window_size}: {error}"
            ))
        })?;

    // 4. Save the inferred pangenome.
    let output_path = output_dir.join(format!("{organism}_peeled.unimog"));

    write_unimog_file(&output_path, &pangenome)?;

    println!("    Saved: {}", output_path.display());

    Ok(())
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let experiment_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let project_root = experiment_dir.join("../..");

    let input_dir = project_root.join(
        "experiments/01_adjacency_generation/results/adjacency_graphs"
    );

    let output_root = project_root.join(
        "experiments/02_mst_peeling/results"
    );

    let window_directories = find_window_directories(&input_dir)?;

    if window_directories.is_empty() {
        return Err(format!(
            "No window directories found in {}",
            input_dir.display()
        ).into());
    }

    // One ID pool for the entire experiment.
    let mut id_pool = GlobalIDPool::new(0);

    for window_dir in window_directories {
        let window_size = extract_window_size(&window_dir)?;

        // Keep results separated by window size.
        let window_output_dir =
            output_root.join(format!("window_{window_size}"));

        fs::create_dir_all(&window_output_dir)?;

        let graph_files = find_adjacency_graph_files(&window_dir)?;

        if graph_files.is_empty() {
            println!("  Warning: no CSV files found.");
            continue;
        }

        let progress = ProgressBar::new(graph_files.len() as u64);

        progress.set_style(
            ProgressStyle::with_template(
                "[{bar:40.cyan/blue}] {pos}/{len} {spinner:.green} {msg} ({elapsed_precise})"
            )?
                .progress_chars("##-"),
        );

        // Refresh the display while a long inference is running.
        progress.enable_steady_tick(Duration::from_millis(100));

        for graph_file in graph_files {
            let organism = extract_organism_name(&graph_file)?;

            progress.set_message(organism.clone());

            process_adjacency_graph(
                &graph_file,
                &window_output_dir,
                window_size,
                &mut id_pool,
            )?;

            progress.inc(1);
        }

        progress.finish_with_message("Completed");
    }

    println!("\nMST peeling experiment completed successfully.");
    println!("\n Done :) \n");
    Ok(())
}
