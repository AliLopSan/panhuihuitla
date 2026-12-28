use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use panhuihuitla_core::io::adjacency_graph::{read_adjacency_graph, write_adjacency_graph};
use panhuihuitla_core::model::WeightedAdjacencyGraph;
use panhuihuitla_core::tree::{Tree, TreeNode};

use crate::configs::ExperimentConfig;
use crate::error::PipelineError;
use crate::steinerization::{
    extract_window_size, find_adjacency_graph_files, find_window_directories,
};

fn multiplicities_error(context: impl Display, error: impl Display) -> PipelineError {
    PipelineError::Multiplicities(format!("{context}: {error}"))
}

/// Loads graph as Weighted adjacency graph
fn load_graphs(directory: &Path) -> Result<HashMap<String, WeightedAdjacencyGraph>, PipelineError> {
    let graph_files = find_adjacency_graph_files(directory).map_err(|error| {
        multiplicities_error(
            format!(
                "Could not discover adjacency files in {}",
                directory.display()
            ),
            error,
        )
    })?;

    let mut graphs = HashMap::with_capacity(graph_files.len());

    for path in graph_files {
        let label = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|stem| !stem.is_empty())
            .ok_or_else(|| multiplicities_error("Invalid adjacency filename", path.display()))?
            .to_owned();

        let graph = read_adjacency_graph(&path).map_err(|error| {
            multiplicities_error(
                format!("Could not read adjacency graph {}", path.display()),
                error,
            )
        })?;

        if graphs.insert(label.clone(), graph).is_some() {
            return Err(multiplicities_error("Duplicate graph identifier", label));
        }
    }

    Ok(graphs)
}

/// Assign graphs to tree
fn assign_graphs_to_tree(
    node: &Rc<RefCell<TreeNode>>,
    graphs: &mut HashMap<String, WeightedAdjacencyGraph>,
) -> Result<(), PipelineError> {
    let (label, children) = {
        let borrowed = node.borrow();
        (borrowed.label.clone(), borrowed.children.clone())
    };

    let label = label.ok_or_else(|| {
        multiplicities_error("Cannot associate graph with tree node", "Node has no label")
    })?;

    let graph = graphs.remove(&label).ok_or_else(|| {
        multiplicities_error(
            "Missing adjacency graph",
            format!("No CSV file found for tree node {label}"),
        )
    })?;

    node.borrow_mut().graph = graph;

    for child in children {
        assign_graphs_to_tree(&child, graphs)?;
    }

    Ok(())
}

/// Check that there are no extra files in there
fn validate_graph_files(
    graphs: &HashMap<String, WeightedAdjacencyGraph>,
) -> Result<(), PipelineError> {
    if !graphs.is_empty() {
        let mut unexpected: Vec<_> = graphs.keys().cloned().collect();
        unexpected.sort_unstable();

        return Err(multiplicities_error(
            "Unexpected adjacency graph files",
            unexpected.join(", "),
        ));
    }

    Ok(())
}

/// Main multiplicity algorithm
/// The multiplicity of an ancestor is the sum of the multiplicities of its children
///
fn process_multiplicities(tree: &Tree) -> Result<(), PipelineError> {
    for node in tree.postorder() {
        let children = node.borrow().children.clone();

        // Leaves already contain their original weighted graphs.
        if children.is_empty() {
            continue;
        }

        let child_graphs: Vec<WeightedAdjacencyGraph> = children
            .iter()
            .map(|child| child.borrow().graph.clone())
            .collect();

        let mut parent = node.borrow_mut();

        // Extract the label before borrowing the graph mutably.
        let node_label = parent.label.as_deref().unwrap_or("<unnamed>").to_owned();

        for (edge, weight) in parent.graph.iter_mut() {
            let mut multiplicity = 0_u32;

            for child_graph in &child_graphs {
                let child_weight = child_graph.get(edge).copied().unwrap_or(0);

                multiplicity = multiplicity.checked_add(child_weight).ok_or_else(|| {
                    multiplicities_error(
                        "Multiplicity overflow",
                        format!(
                            "Could not sum weights for edge ({}, {}) at node {}",
                            edge.0, edge.1, node_label
                        ),
                    )
                })?;
            }

            if multiplicity == 0 {
                return Err(multiplicities_error(
                    "Invalid ancestral adjacency",
                    format!(
                        "Edge ({}, {}) has no contribution from any child of node {}",
                        edge.0, edge.1, node_label
                    ),
                ));
            }

            *weight = multiplicity;
        }
    }

    Ok(())
}

///Helper function
///
/// Copies the original leaf adjacency files to the output directory.
fn copy_leaf_graphs(leaves_dir: &Path, output_dir: &Path) -> Result<(), PipelineError> {
    let graph_files = find_adjacency_graph_files(leaves_dir).map_err(|error| {
        multiplicities_error(
            format!("Could not discover leaf graphs in {}", leaves_dir.display()),
            error,
        )
    })?;

    for source in graph_files {
        let file_name = source.file_name().ok_or_else(|| {
            multiplicities_error("Invalid leaf adjacency filename", source.display())
        })?;

        let destination = output_dir.join(file_name);

        fs::copy(&source, &destination).map_err(|error| {
            multiplicities_error(
                format!(
                    "Could not copy {} to {}",
                    source.display(),
                    destination.display()
                ),
                error,
            )
        })?;
    }

    Ok(())
}

/// Internal graph writer
fn write_internal_graphs(
    node: &Rc<RefCell<TreeNode>>,
    output_dir: &Path,
) -> Result<(), PipelineError> {
    let (label, graph, children) = {
        let borrowed = node.borrow();

        (
            borrowed.label.clone(),
            borrowed.graph.clone(),
            borrowed.children.clone(),
        )
    };

    if !children.is_empty() {
        let label = label.ok_or_else(|| {
            multiplicities_error(
                "Cannot export ancestral graph",
                "Internal node has no label",
            )
        })?;

        if label.is_empty()
            || label == "."
            || label == ".."
            || label.contains('/')
            || label.contains('\\')
        {
            return Err(multiplicities_error("Invalid ancestral node label", label));
        }

        let output_path = output_dir.join(format!("{label}.csv"));

        write_adjacency_graph(&output_path, &graph).map_err(|error| {
            multiplicities_error(format!("Could not write {}", output_path.display()), error)
        })?;
    }

    for child in children {
        write_internal_graphs(&child, output_dir)?;
    }

    Ok(())
}

/// Process one window
///
/// Process one window.
fn process_window(
    leaves_dir: &Path,
    ancestor_dir: &Path,
    output_dir: &Path,
    newick_content: &str,
    window_size: usize,
) -> Result<(), PipelineError> {
    // Load the original weighted graphs from the leaves.
    println!("  Loading leaf graphs...");
    let mut graphs = load_graphs(leaves_dir)?;

    if graphs.is_empty() {
        return Err(multiplicities_error(
            "No leaf adjacency graphs found",
            leaves_dir.display(),
        ));
    }

    println!("  Copying original leaf graphs...");
    copy_leaf_graphs(leaves_dir, output_dir)?;

    // Load the ancestral graphs produced by steinerization.
    println!("  Loading ancestral graphs...");
    let ancestor_graphs = load_graphs(ancestor_dir)?;

    if ancestor_graphs.is_empty() {
        return Err(multiplicities_error(
            "No ancestral adjacency graphs found",
            ancestor_dir.display(),
        ));
    }

    // Combine both sets of graphs, checking for duplicate identifiers.
    for (label, graph) in ancestor_graphs {
        if graphs.insert(label.clone(), graph).is_some() {
            return Err(multiplicities_error("Duplicate graph identifier", label));
        }
    }

    // Parse a fresh tree for this window.
    let tree = Tree::parse_newick(newick_content).map_err(|error| {
        multiplicities_error(
            format!("Could not parse Newick tree for window {window_size}"),
            error,
        )
    })?;

    let root = tree
        .root
        .as_ref()
        .ok_or_else(|| multiplicities_error("Cannot process tree", "The tree is empty"))?;

    // Associate each graph with its corresponding tree node.
    assign_graphs_to_tree(root, &mut graphs)?;

    // Ensure that every input graph was consumed.
    validate_graph_files(&graphs)?;

    // Reconstruct ancestral multiplicities bottom-up.
    println!("  Computing multiplicities in postorder...");
    process_multiplicities(&tree)?;

    // Export the reconstructed ancestral graphs.
    println!("  Writing ancestral graphs...");
    write_internal_graphs(root, output_dir)?;

    println!("  Multiplicities completed for window {window_size}.");

    Ok(())
}

/// Runs the multiplicity reconstruction pipeline.
pub fn run(config: &ExperimentConfig, project_root: &Path) -> Result<(), PipelineError> {
    let leaves_dir = project_root.join(&config.preprocessing.directory);
    let ancestors_dir = project_root.join(&config.steinerization.directory);
    let output_dir = project_root.join(&config.multiplicities.directory);
    let tree_dir = project_root.join(&config.tree.directory);

    println!("\n=== Step 3: Multiplicities ===");

    // Read the shared Newick tree once.
    let tree_path = crate::steinerization::find_tree_file(&tree_dir)?;
    let newick_content = crate::steinerization::read_tree_content(&tree_path)?;

    // Discover leaf window directories.
    let window_directories = find_window_directories(&leaves_dir).map_err(|error| {
        multiplicities_error(
            format!(
                "Could not discover window directories in {}",
                leaves_dir.display()
            ),
            error,
        )
    })?;

    if window_directories.is_empty() {
        return Err(multiplicities_error(
            "No window directories found",
            leaves_dir.display(),
        ));
    }

    // Process each window independently.
    for window_dir in window_directories {
        let window_size = extract_window_size(&window_dir)
            .map_err(|error| multiplicities_error("Invalid window directory", error))?;

        println!("\nProcessing window size {window_size}...");

        let ancestor_window_dir = ancestors_dir.join(format!("window_{window_size}"));

        let window_output_dir = output_dir.join(format!("window_{window_size}"));

        if !ancestor_window_dir.is_dir() {
            return Err(multiplicities_error(
                "Missing steinerization output",
                ancestor_window_dir.display(),
            ));
        }

        fs::create_dir_all(&window_output_dir).map_err(|error| {
            multiplicities_error(
                format!(
                    "Could not create output directory {}",
                    window_output_dir.display()
                ),
                error,
            )
        })?;

        process_window(
            &window_dir,
            &ancestor_window_dir,
            &window_output_dir,
            &newick_content,
            window_size,
        )?;
    }

    println!("\nMultiplicities completed successfully.");

    Ok(())
}
