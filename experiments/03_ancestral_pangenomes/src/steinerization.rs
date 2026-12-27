/// This pipeline is organized in these steps
/// 1) Locate adjacencies csvs and the corresponding tree
/// 2) Read newick tree
/// 3) Encode all adjacencies
/// 4) Run reconstruct ancestral adjacencies
/// 5) Save adjacencies as .csv
use fixedbitset::FixedBitSet;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use panhuihuitla_core::datastructures::AdjacencyIndex;
use panhuihuitla_core::io::adjacency_graph::write_adjacency_graph;
use panhuihuitla_core::reconstruction::ancestral::reconstruct_ancestral_adjacencies;
use panhuihuitla_core::reconstruction::encoding::{build_global_index, encode_file};
use panhuihuitla_core::tree::{Tree, TreeNode};

use crate::configs::ExperimentConfig;
use crate::error::PipelineError;

fn steinerization_error(context: impl Display, error: impl Display) -> PipelineError {
    PipelineError::Steinerization(format!("{context}: {error}"))
}

/// Finds all directories named window_* inside the input directory.
pub fn find_window_directories(dir: &Path) -> io::Result<Vec<PathBuf>> {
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
pub fn find_adjacency_graph_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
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
pub fn extract_window_size(path: &Path) -> Result<usize, String> {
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
pub fn extract_organism_name(path: &Path) -> Result<String, String> {
    let name = path
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid graph filename: {}", path.display()))?;

    if name.is_empty() {
        return Err(format!("Empty organism name in {}", path.display()));
    }

    Ok(name.to_string())
}

pub fn find_tree_file(tree_dir: &Path) -> Result<PathBuf, PipelineError> {
    let tree_path = tree_dir.join("tree_3.nwk");

    if !tree_path.is_file() {
        return Err(steinerization_error(
            "Newick tree file not found",
            tree_path.display(),
        ));
    }

    Ok(tree_path)
}

pub fn read_tree_content(tree_path: &Path) -> Result<String, PipelineError> {
    fs::read_to_string(tree_path).map_err(|error| {
        steinerization_error(
            format!("Could not read Newick tree {}", tree_path.display()),
            error,
        )
    })
}

fn process_window(
    window_dir: &Path,
    output_dir: &Path,
    newick_content: &str,
    window_size: usize,
) -> Result<(), PipelineError> {
    // 1. Discover organism adjacency files.
    let graph_files = find_adjacency_graph_files(window_dir).map_err(|error| {
        steinerization_error(
            format!(
                "Could not discover adjacency files in {}",
                window_dir.display()
            ),
            error,
        )
    })?;

    if graph_files.is_empty() {
        println!("  Warning: no adjacency CSV files found.");
        return Ok(());
    }

    // 2. Build one global index shared by all organisms.
    let index = build_global_index(&graph_files).map_err(|error| {
        steinerization_error(
            format!("Could not build global index for window {window_size}"),
            error,
        )
    })?;

    // 3. Parse a fresh tree for this window.
    let tree = Tree::parse_newick(newick_content).map_err(|error| {
        steinerization_error(
            format!("Could not parse Newick tree for window {window_size}"),
            error,
        )
    })?;

    // 4. Encode each organism using the same global index.
    let leaf_bitsets = encode_organisms(&graph_files, &index)?;

    // 5. Reconstruct and export ancestral graphs.
    process_adjacencies(&tree, &leaf_bitsets, &index, output_dir)?;

    println!("  Exported ancestral graphs for window {window_size}.");

    Ok(())
}

fn process_adjacencies(
    tree: &Tree,
    leaf_bitsets: &HashMap<String, FixedBitSet>,
    index: &AdjacencyIndex,
    output_dir: &Path,
) -> Result<(), PipelineError> {
    reconstruct_ancestral_adjacencies(tree, leaf_bitsets, index).map_err(|error| {
        steinerization_error("Could not reconstruct ancestral adjacencies", error)
    })?;

    write_ancestral_graphs(tree, output_dir)?;

    Ok(())
}

fn encode_organisms(
    graph_files: &[PathBuf],
    index: &AdjacencyIndex,
) -> Result<HashMap<String, FixedBitSet>, PipelineError> {
    let mut leaf_bitsets = HashMap::with_capacity(graph_files.len());

    for graph_file in graph_files {
        let organism = extract_organism_name(graph_file).map_err(|error| {
            steinerization_error(
                format!("Could not identify organism in {}", graph_file.display()),
                error,
            )
        })?;

        let bits = encode_file(graph_file, index).map_err(|error| {
            steinerization_error(format!("Could not encode organism {organism}"), error)
        })?;

        if leaf_bitsets.insert(organism.clone(), bits).is_some() {
            return Err(steinerization_error(
                "Duplicate organism identifier",
                organism,
            ));
        }
    }

    Ok(leaf_bitsets)
}

/// Collects all internal nodes of the tree, including the root.
fn collect_internal_nodes(node: &Rc<RefCell<TreeNode>>, nodes: &mut Vec<Rc<RefCell<TreeNode>>>) {
    let children = node.borrow().children.clone();

    if children.is_empty() {
        return;
    }

    nodes.push(Rc::clone(node));

    for child in children {
        collect_internal_nodes(&child, nodes);
    }
}

/// Writes the reconstructed adjacency graphs of all internal nodes.
fn write_ancestral_graphs(tree: &Tree, output_dir: &Path) -> Result<(), PipelineError> {
    let root = tree.root.as_ref().ok_or_else(|| {
        steinerization_error("Cannot export ancestral graphs", "The tree is empty")
    })?;

    let mut internal_nodes = Vec::new();
    collect_internal_nodes(root, &mut internal_nodes);

    let mut written_labels = HashSet::with_capacity(internal_nodes.len());

    for node in internal_nodes {
        let (label, graph) = {
            let borrowed = node.borrow();
            (borrowed.label.clone(), borrowed.graph.clone())
        };

        let node_name = label.ok_or_else(|| {
            steinerization_error(
                "Cannot export ancestral graph",
                "An internal node has no label",
            )
        })?;

        if node_name.is_empty()
            || node_name == "."
            || node_name == ".."
            || node_name.contains('/')
            || node_name.contains('\\')
        {
            return Err(steinerization_error(
                "Invalid ancestral node label",
                node_name,
            ));
        }

        if !written_labels.insert(node_name.clone()) {
            return Err(steinerization_error(
                "Duplicate ancestral node label",
                node_name,
            ));
        }

        let output_path = output_dir.join(format!("{node_name}.csv"));

        write_adjacency_graph(&output_path, &graph).map_err(|error| {
            steinerization_error(format!("Could not write {}", output_path.display()), error)
        })?;
    }

    Ok(())
}

///Main function for the steinerization pipeline
/// Runs the steinerization pipeline.
pub fn run(config: &ExperimentConfig, project_root: &Path) -> Result<(), PipelineError> {
    let input_dir = project_root.join(&config.preprocessing.directory);
    let output_dir = project_root.join(&config.steinerization.directory);
    let tree_dir = project_root.join(&config.tree.directory);

    println!("\n=== Step 2: Steinerization ===");

    // 1. Read the shared Newick tree once.
    let tree_path = find_tree_file(&tree_dir)?;
    let newick_content = read_tree_content(&tree_path)?;

    // 2. Discover all window directories.
    let window_directories = find_window_directories(&input_dir).map_err(|error| {
        steinerization_error(
            format!(
                "Could not discover window directories in {}",
                input_dir.display()
            ),
            error,
        )
    })?;

    if window_directories.is_empty() {
        return Err(steinerization_error(
            "No window directories found",
            input_dir.display(),
        ));
    }

    // 3. Process each window independently.
    for window_dir in window_directories {
        let window_size = extract_window_size(&window_dir)
            .map_err(|error| steinerization_error("Invalid window directory", error))?;

        println!("\nProcessing window size {window_size}...");

        let window_output_dir = output_dir.join(format!("window_{window_size}"));

        fs::create_dir_all(&window_output_dir).map_err(|error| {
            steinerization_error(
                format!(
                    "Could not create output directory {}",
                    window_output_dir.display()
                ),
                error,
            )
        })?;

        process_window(
            &window_dir,
            &window_output_dir,
            &newick_content,
            window_size,
        )?;
    }

    println!("\nSteinerization completed successfully.");

    Ok(())
}
