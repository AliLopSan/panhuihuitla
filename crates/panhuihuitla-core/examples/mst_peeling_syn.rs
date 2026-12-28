use std::path::PathBuf;
use std::process;
use std::time::Instant;
use std::{env, fs};

use panhuihuitla_core::datastructures::genome::WeightedAdjacencyGraph;
use panhuihuitla_core::io::unimog::reader::{AdjacencyGenome, read_unimog_file};
use panhuihuitla_core::io::unimog::writer::write_unimog_file;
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
    let mut args = env::args().skip(1);

    let input_dir = match args.next() {
        Some(dir) => PathBuf::from(dir),
        None => {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/genomes/aristolochia.unimog")
        }
    };

    let output_uni = match args.next() {
        Some(out) => PathBuf::from(out),
        None => PathBuf::from("results/inference/test/aristolochia_peeled.unimog"),
    };

    if let Some(parent) = output_uni.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    println!("Parsing UNIMOG file: {}", input_dir.display());
    let start = Instant::now();

    let genomes = match read_unimog_file(&input_dir, 2) {
        Ok(g) => g,
        Err(err) => {
            eprintln!("Error parsing {}: {err}", input_dir.display());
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
    let pangenome = run_mst_inference(&combined_graph, "inf", &mut id_pool)?;
    println!(
        "Pangenome '{}' has {} genome(s).",
        pangenome.id(),
        pangenome.len()
    );

    write_unimog_file(output_uni, &pangenome);

    Ok(())
}
