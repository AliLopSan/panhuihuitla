use std::env;
use std::path::PathBuf;
use std::process;
use std::time::Instant;

use panhuihuitla_core::datastructures::genome::WeightedAdjacencyGraph;
use panhuihuitla_core::io::unimog::reader::{read_unimog_file, AdjacencyGenome};
use panhuihuitla_core::peeling::pipeline::run_mst_inference;
use panhuihuitla_core::tools::id_pool::GlobalIDPool;

pub fn combine_genomes_to_graph(genomes: &[AdjacencyGenome]) -> WeightedAdjacencyGraph {
    let mut combined = WeightedAdjacencyGraph::default();

    for genome in genomes {
        for (&edge, &weight) in &genome.graph {
            let entry = combined.entry(edge).or_insert(0);
            *entry += weight;
        }
    }
    combined
}

fn main() -> Result<(), String> {
    let path = match env::args().nth(1) {
        Some(arg) => PathBuf::from(arg),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/synthetic/ground_truth.unimog"),
    };

    println!("Parsing UNIMOG file: {}", path.display());
    let start = Instant::now();

    let genomes = match read_unimog_file(&path) {
        Ok(g) => g,
        Err(err) => {
            eprintln!("Error parsing {}: {err}", path.display());
            process::exit(1);
        }
    };

    let elapsed = start.elapsed();
    println!("Parsed {} genome(s) in {:.2?}\n", genomes.len(), elapsed);

    if genomes.is_empty() {
        return Err("UNIMOG file contained no genomes".to_string());
    }

    let combined_graph = combine_genomes_to_graph(&genomes);
    if combined_graph.is_empty() {
        return Err("Combined adjacency graph has no edges".to_string());
    }

    let mut id_pool = GlobalIDPool::new(0);
    println!("\t Running MST inference...");
    let pangenome = run_mst_inference(&combined_graph, "pang", &mut id_pool)?;
    println!(
        "Pangenome '{}' has {} genome(s).",
        pangenome.id(),
        pangenome.len()
    );

    Ok(())
}