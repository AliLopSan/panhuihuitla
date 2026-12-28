use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::Instant;

use panhuihuitla_core::io::unimog::read_unimog_file;
use panhuihuitla_core::tree::Tree;

fn main() {
    let mut args = env::args().skip(1);

    // Arg 1: Path to the NCBI taxonomy Newick tree file (defaults to data/trees/common_tree.nwk)
    let tree_path = match args.next() {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/trees/common_tree.nwk"),
    };

    // Arg 2: Path to the genomes folder or file for leaf validation (optional)
    let genomes_dir = match args.next() {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/genomes/"),
    };

    println!("----------------------------------------------------");
    println!(
        " 1. Loading NCBI Taxonomy Tree from: {}",
        tree_path.display()
    );
    println!("----------------------------------------------------");

    let newick_content = match fs::read_to_string(&tree_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Error reading tree file {}: {err}", tree_path.display());
            eprintln!(
                "Tip: Place your NCBI Newick file at data/trees/ncbi_taxonomy.nwk or pass path via CLI."
            );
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

    // Compute basic tree statistics using our stack-safe methods
    let total_nodes = tree.len();
    let num_leaves = tree.leaves().count();
    let num_inner = tree.inner_nodes().count();

    println!("  -> Successfully parsed tree in {:.2?}", parse_duration);
    println!("  -> Total Nodes:       {total_nodes}");
    println!("  -> Leaf Nodes:        {num_leaves}");
    println!("  -> Internal Nodes:    {num_inner}");
    println!("====================================================\n");

    // 2. Leaf-to-Genome Validation Phase
    if genomes_dir.exists() && genomes_dir.is_dir() {
        println!("----------------------------------------------------");
        println!(
            " 2. Validating Leaf Nodes against Genomes in: {}",
            genomes_dir.display()
        );
        println!("----------------------------------------------------");

        // Load all .unimog / .txt genomes from the folder
        let mut all_genomes = Vec::new();
        if let Ok(entries) = fs::read_dir(&genomes_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if ext.eq_ignore_ascii_case("unimog") || ext.eq_ignore_ascii_case("txt") {
                            if let Ok(genomes) = read_unimog_file(&path, 2) {
                                all_genomes.extend(genomes);
                            }
                        }
                    }
                }
            }
        }

        let genome_ids: std::collections::HashSet<String> =
            all_genomes.iter().map(|g| g.genome_id.clone()).collect();

        // Build a case-insensitive lookup map: normalized_id -> original_id
        let mut genome_map: std::collections::HashMap<String, String> =
            std::collections::HashMap::default();
        for g in &all_genomes {
            let normalized = g.genome_id.to_lowercase();
            genome_map.insert(normalized, g.genome_id.clone());
        }

        println!("  -> Loaded {} genome(s) from disk.", genome_map.len());

        let mut matched_leaves = 0;
        let mut missing_leaves = Vec::new();

        for leaf in tree.leaves() {
            let label = leaf.borrow().label.clone().unwrap_or_default();
            let normalized_label = label.to_lowercase();

            if genome_map.contains_key(&normalized_label) {
                matched_leaves += 1;
            } else {
                missing_leaves.push(label);
            }
        }

        println!("  -> Matched Leaves:    {matched_leaves} / {num_leaves}");
        if !missing_leaves.is_empty() {
            println!("  -> WARNING: The following tree leaves had no matching UNIMOG genome:");
            for missing in &missing_leaves {
                println!("     - {missing}");
            }
        } else {
            println!("  -> SUCCESS: All tree leaves perfectly match the available genomes!");
        }
        println!("====================================================\n");
    } else {
        println!(
            "Skipping leaf-to-genome validation (genomes path '{}' not found).",
            genomes_dir.display()
        );
    }
}
