use panhuihuitla_core::algorithm::{AncestralReconstructionRule, MajorityUnitaryRule};
use panhuihuitla_core::io::unimog::{AdjacencyGenome, read_unimog_file};
use panhuihuitla_core::model::WeightedAdjacencyGraph;
use panhuihuitla_core::tree::{Tree, TreeNode};
use rustc_hash::FxHashMap;
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process;
use std::rc::Rc;
use std::time::Instant;

/// Returns the node's label if present.
/// If missing: uses "Root" when `node_rc` is `tree.root`,
/// otherwise uses "Unknown_n" with an incrementing counter.
fn resolve_node_name(
    node_rc: &Rc<RefCell<TreeNode>>,
    tree: &Tree,
    unknown_counter: &mut usize,
) -> String {
    // Read the existing label in a short borrow block
    let existing_label: Option<String> = {
        let borrowed = node_rc.borrow();
        borrowed.label.clone()
    };

    if let Some(text) = existing_label {
        let trimmed = text.trim().to_string();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }

    // Check if `node_rc` points to the same allocation as `tree.root`
    let is_root = match &tree.root {
        Some(root_rc) => Rc::ptr_eq(node_rc, root_rc),
        None => false,
    };

    if is_root {
        return "Root".to_string();
    }

    // Otherwise assign Unknown_n
    *unknown_counter += 1;
    format!("Unknown_{}", unknown_counter)
}

struct GenomeStats {
    genome: String,
    nodes: usize,
    edges: usize,
    sum: u64,
    min_degree: usize,
    max_degree: usize,
    avg_degree: f64,
    min_weight: u32,
    max_weight: u32,
    avg_weight: f64,
}

fn compute_stats(ag: &AdjacencyGenome) -> GenomeStats {
    let edges = ag.graph.len();

    let mut sum: u64 = 0;
    let mut min_weight = u32::MAX;
    let mut max_weight = 0;
    let mut degrees: FxHashMap<u32, usize> = FxHashMap::default();

    for (&(u, v), &w) in &ag.graph {
        sum += u64::from(w);
        if w < min_weight {
            min_weight = w;
        }
        if w > max_weight {
            max_weight = w;
        }

        let u_deg = degrees.entry(u).or_insert(0);
        *u_deg += 1;

        let v_deg = degrees.entry(v).or_insert(0);
        *v_deg += 1;
    }

    let (min_w, max_w, avg_w) = if edges == 0 {
        (0, 0, 0.0)
    } else {
        (min_weight, max_weight, sum as f64 / edges as f64)
    };

    let nodes = degrees.len();
    let (min_deg, max_deg, avg_deg) = if nodes == 0 {
        (0, 0, 0.0)
    } else {
        let mut min_d = usize::MAX;
        let mut max_d = 0;
        let mut deg_sum: usize = 0;

        for &d in degrees.values() {
            if d < min_d {
                min_d = d;
            }
            if d > max_d {
                max_d = d;
            }
            deg_sum += d;
        }

        (min_d, max_d, deg_sum as f64 / nodes as f64)
    };

    GenomeStats {
        genome: ag.genome_id.clone(),
        nodes,
        edges,
        sum,
        min_degree: min_deg,
        max_degree: max_deg,
        avg_degree: avg_deg,
        min_weight: min_w,
        max_weight: max_w,
        avg_weight: avg_w,
    }
}

fn escape_csv(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        let escaped = field.replace('"', "\"\"");
        return format!("\"{}\"", escaped);
    }
    field.to_string()
}

/// Helper to read a node's label cleanly without chained combinators.
fn get_node_label(
    node_rc: &std::rc::Rc<std::cell::RefCell<panhuihuitla_core::tree::TreeNode>>,
) -> String {
    let borrowed = node_rc.borrow();
    match &borrowed.label {
        Some(text) => text.clone(),
        None => String::new(),
    }
}

fn main() {
    let mut args = env::args().skip(1);

    // Arg 1: Path to the Newick tree file
    let tree_path = match args.next() {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/trees/common_tree.nwk"),
    };

    // Arg 2: Path to the genomes folder
    let genomes_dir = match args.next() {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/genomes/genomes_tree3/"),
    };

    // Arg 3: Output CSV path
    let output_csv = match args.next() {
        Some(p) => PathBuf::from(p),
        None => {
            let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../results");
            let _ = fs::create_dir_all(&out_dir);
            out_dir.join("tree_unitary_reconstruction_stats.csv")
        }
    };

    println!("----------------------------------------------------");
    println!(" 1. Loading Tree from: {}", tree_path.display());
    println!("----------------------------------------------------");

    let newick_content = match fs::read_to_string(&tree_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Error reading tree file {}: {err}", tree_path.display());
            process::exit(1);
        }
    };

    let start = Instant::now();
    let tree = match Tree::parse_newick(&newick_content) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Error parsing Newick tree: {err}");
            process::exit(1);
        }
    };
    let parse_duration = start.elapsed();

    println!("  -> Parsed tree in {:.2?}", parse_duration);
    println!("  -> Total Nodes:    {}", tree.len());
    println!("  -> Leaf Nodes:     {}", tree.leaves().count());
    println!("  -> Internal Nodes: {}", tree.inner_nodes().count());

    // 2. Load leaf genomes from disk into a lookup map (lowercased ID -> AdjacencyGenome)
    println!("\n----------------------------------------------------");
    println!(" 2. Loading Genomes from: {}", genomes_dir.display());
    println!("----------------------------------------------------");

    let mut genome_by_lower_id: HashMap<String, AdjacencyGenome> = HashMap::new();

    if genomes_dir.exists() && genomes_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&genomes_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }

                let ext_matches = match path.extension() {
                    Some(ext) => {
                        ext.eq_ignore_ascii_case("unimog") || ext.eq_ignore_ascii_case("txt")
                    }
                    None => false,
                };

                if ext_matches {
                    if let Ok(loaded_genomes) = read_unimog_file(&path, 2) {
                        for ag in loaded_genomes {
                            let key = ag.genome_id.to_lowercase();
                            genome_by_lower_id.insert(key, ag);
                        }
                    }
                }
            }
        }
    } else {
        eprintln!(
            "Error: Genomes directory '{}' not found.",
            genomes_dir.display()
        );
        process::exit(1);
    }

    println!("  -> Loaded {} genome(s).", genome_by_lower_id.len());

    // 3. Walk the tree in postorder and build a WeightedAdjacencyGraph for every node.
    // Postorder visits children before their parent, so child graphs are always ready first.
    println!("\n----------------------------------------------------");
    println!(" 3. Reconstructing Ancestral Graphs (MajorityUnitaryRule)");
    println!("----------------------------------------------------");

    let rule = MajorityUnitaryRule;

    // Map raw node pointer -> resolved name (e.g., "Root", "Unknown_1", or Newick label)
    let mut ptr_to_name: HashMap<*const RefCell<TreeNode>, String> = HashMap::new();
    // Map resolved name -> reconstructed/loaded graph
    let mut name_to_graph: HashMap<String, WeightedAdjacencyGraph> = HashMap::new();
    let mut all_records: Vec<AdjacencyGenome> = Vec::new();
    let mut unknown_counter: usize = 0;

    for node_rc in tree.postorder() {
        let node_ptr: *const RefCell<TreeNode> = Rc::as_ptr(&node_rc);
        let label = resolve_node_name(&node_rc, &tree, &mut unknown_counter);
        ptr_to_name.insert(node_ptr, label.clone());

        let is_leaf = {
            let borrowed = node_rc.borrow();
            borrowed.is_leaf()
        };

        if is_leaf {
            let lookup_key = label.to_lowercase();
            let graph = match genome_by_lower_id.get(&lookup_key) {
                Some(ag) => ag.graph.clone(),
                None => {
                    eprintln!(
                        "Warning: No genome found for leaf '{}'; using empty graph.",
                        label
                    );
                    WeightedAdjacencyGraph::default()
                }
            };

            name_to_graph.insert(label.clone(), graph.clone());
            all_records.push(AdjacencyGenome {
                genome_id: label,
                graph,
            });
        } else {
            // Collect child pointers in a short borrow block
            let child_ptrs: Vec<*const RefCell<TreeNode>> = {
                let borrowed = node_rc.borrow();
                let mut ptrs = Vec::new();
                for child_rc in &borrowed.children {
                    ptrs.push(Rc::as_ptr(child_rc));
                }
                ptrs
            };

            // Look up each child's resolved name and clone its graph
            let mut owned_child_graphs: Vec<WeightedAdjacencyGraph> = Vec::new();
            for child_ptr in child_ptrs {
                if let Some(child_name) = ptr_to_name.get(&child_ptr) {
                    if let Some(child_graph) = name_to_graph.get(child_name) {
                        owned_child_graphs.push(child_graph.clone());
                    }
                }
            }

            // Build slice of references for rule.reconstruct(...)
            let mut child_refs: Vec<&WeightedAdjacencyGraph> = Vec::new();
            for g in &owned_child_graphs {
                child_refs.push(g);
            }

            let ancestral_graph = rule.reconstruct(&child_refs);
            println!(
                "  -> Inner node '{}': {} edges reconstructed",
                label,
                ancestral_graph.len()
            );

            name_to_graph.insert(label.clone(), ancestral_graph.clone());
            all_records.push(AdjacencyGenome {
                genome_id: label,
                graph: ancestral_graph,
            });
        }
    }

    // 4. Compute stats and write CSV
    if let Some(parent) = output_csv.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    let out_file = File::create(&output_csv).unwrap_or_else(|err| {
        eprintln!("Failed to create {}: {err}", output_csv.display());
        process::exit(1);
    });
    let mut writer = BufWriter::new(out_file);

    writeln!(
        writer,
        "genome,nodes,edges,sum,min degree,max degree,average degree,min weight,max weight,average weight"
    )
        .expect("Failed to write CSV header");

    let mut all_stats: Vec<GenomeStats> = Vec::new();
    for record in &all_records {
        let stats = compute_stats(record);
        writeln!(
            writer,
            "{},{},{},{},{},{},{:.4},{},{},{:.4}",
            escape_csv(&stats.genome),
            stats.nodes,
            stats.edges,
            stats.sum,
            stats.min_degree,
            stats.max_degree,
            stats.avg_degree,
            stats.min_weight,
            stats.max_weight,
            stats.avg_weight
        )
        .expect("Failed to write CSV row");
        all_stats.push(stats);
    }

    writer.flush().expect("Failed to flush CSV output");

    println!("\n  -> Exported CSV to: {}", output_csv.display());
    println!("====================================================");
    println!(
        "{:<25} | {:<6} | {:<6} | {:<10} | {:<8} | {:<8}",
        "Node/Genome", "Nodes", "Edges", "SumWeight", "MinDeg", "MaxDeg"
    );
    println!("{:-<72}", "");
    for s in &all_stats {
        println!(
            "{:<25} | {:<6} | {:<6} | {:<10} | {:<8} | {:<8}",
            s.genome, s.nodes, s.edges, s.sum, s.min_degree, s.max_degree
        );
    }
    println!("====================================================");
}
