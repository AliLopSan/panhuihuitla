use std::env;
use std::path::PathBuf;
use std::process;
use std::time::Instant;

use panhuihuitla_core::io::unimog::reader::read_unimog_file;
use rustc_hash::FxHashMap;

fn main() {
    let path = match env::args().nth(1) {
        Some(arg) => PathBuf::from(arg),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/genomes/aristolochia.unimog"),
    };

    println!("Parsing UNIMOG file: {}", path.display());
    let start = Instant::now();

    let genomes = match read_unimog_file(&path,2) {
        Ok(g) => g,
        Err(err) => {
            eprintln!("Error parsing {}: {err}", path.display());
            process::exit(1);
        }
    };

    let elapsed = start.elapsed();
    println!("Parsed {} genome(s) in {:.2?}\n", genomes.len(), elapsed);

    for genome in &genomes {
        // 1. Calculate Adjacency Weight Statistics
        let weights: Vec<u32> = genome.graph.values().copied().collect();
        let min_weight = weights.iter().min().copied().unwrap_or(0);
        let max_weight = weights.iter().max().copied().unwrap_or(0);
        let avg_weight = if weights.is_empty() {
            0.0
        } else {
            weights.iter().sum::<u32>() as f64 / weights.len() as f64
        };
        let total_adjacencies: u32 = weights.iter().sum();

        // 2. Calculate Node Degree Statistics
        let mut node_degrees: FxHashMap<u32, usize> = FxHashMap::default();
        for &(u, v) in genome.graph.keys() {
            *node_degrees.entry(u).or_insert(0) += 1;
            *node_degrees.entry(v).or_insert(0) += 1;
        }

        let degrees: Vec<usize> = node_degrees.values().copied().collect();
        let min_deg = degrees.iter().min().copied().unwrap_or(0);
        let max_deg = degrees.iter().max().copied().unwrap_or(0);
        let avg_deg = if degrees.is_empty() {
            0.0
        } else {
            degrees.iter().sum::<usize>() as f64 / degrees.len() as f64
        };
        let unique_genes = node_degrees.len();

        // 3. Print Report for this Genome
        println!("====================================================");
        println!(" Genome: {}", genome.genome_id);
        println!("====================================================");
        println!("  Unique Genes (Nodes): {:<10}", unique_genes);
        println!("  Total Adjacencies (Edges): {:<10} (Sum of weights: {})", genome.graph.len(), total_adjacencies);
        println!("----------------------------------------------------");
        println!("  Node Degrees:");
        println!("    - Min:     {:<10}", min_deg);
        println!("    - Max:     {:<10}", max_deg);
        println!("    - Average: {:<10.2}", avg_deg);
        println!("----------------------------------------------------");
        println!("  Adjacency Weights (Frequencies):");
        println!("    - Min:     {:<10}", min_weight);
        println!("    - Max:     {:<10}", max_weight);
        println!("    - Average: {:<10.2}", avg_weight);
        println!("====================================================\n");
    }
}