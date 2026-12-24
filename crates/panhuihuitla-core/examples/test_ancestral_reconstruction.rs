use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::process;

use panhuihuitla_core::algorithm::{AncestralReconstructionRule, MajorityUnitaryRule};
use panhuihuitla_core::io::unimog::{AdjacencyGenome, read_unimog_file};
use rustc_hash::FxHashMap;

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

        *degrees.entry(u).or_insert(0) += 1;
        *degrees.entry(v).or_insert(0) += 1;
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
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn main() {
    let mut args = env::args().skip(1);

    // Arg 1 & 2: Paths to two UNIMOG files
    let path1 = match args.next() {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/genomes/genomes_tree3/vitis.unimog.txt"),
    };

    let path2 = match args.next() {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/genomes/genomes_tree3/lindenbergia.unimog.txt"),
    };

    // Arg 3: Output CSV path
    let output_csv = match args.next() {
        Some(p) => PathBuf::from(p),
        None => {
            let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../results");
            let _ = fs::create_dir_all(&out_dir);
            out_dir.join("pair_reconstruction_stats.csv")
        }
    };

    println!("----------------------------------------------------");
    println!(" Ancestral Reconstruction for a pair Test");
    println!("----------------------------------------------------");
    println!("  -> Genome 1 Source: {}", path1.display());
    println!("  -> Genome 2 Source: {}", path2.display());

    // 1. Read Genomes
    let genomes1 = read_unimog_file(&path1, 2).unwrap_or_else(|err| {
        eprintln!("Error reading {}: {err}", path1.display());
        process::exit(1);
    });
    let genomes2 = read_unimog_file(&path2, 2).unwrap_or_else(|err| {
        eprintln!("Error reading {}: {err}", path2.display());
        process::exit(1);
    });

    if genomes1.is_empty() || genomes2.is_empty() {
        eprintln!("Error: One or both UNIMOG files contain no genomes.");
        process::exit(1);
    }

    let g1 = &genomes1[0];
    let g2 = &genomes2[0];

    // 2. Run Ancestral Reconstruction Rule (MajorityMaxWeightRule)
    let rule = MajorityUnitaryRule;
    let child_graphs = vec![&g1.graph, &g2.graph];
    let ancestral_graph = rule.reconstruct(&child_graphs);

    // Wrap ancestor graph into an AdjacencyGenome to reuse compute_stats seamlessly
    let ancestor_genome = AdjacencyGenome {
        genome_id: "Reconstructed_Ancestor".to_string(),
        graph: ancestral_graph,
    };

    // 3. Compute Comprehensive Stats
    let stats1 = compute_stats(g1);
    let stats2 = compute_stats(g2);
    let stats_ancestor = compute_stats(&ancestor_genome);

    // 4. Export to CSV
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

    for s in &[&stats1, &stats2, &stats_ancestor] {
        writeln!(
            writer,
            "{},{},{},{},{},{},{:.4},{},{},{:.4}",
            escape_csv(&s.genome),
            s.nodes,
            s.edges,
            s.sum,
            s.min_degree,
            s.max_degree,
            s.avg_degree,
            s.min_weight,
            s.max_weight,
            s.avg_weight
        )
        .expect("Failed to write CSV row");
    }

    writer.flush().expect("Failed to flush CSV output");

    println!(
        "  -> Successfully exported stats to: {}",
        output_csv.display()
    );
    println!("====================================================");
    println!(
        "{:<25} | {:<6} | {:<6} | {:<10} | {:<8} | {:<8}",
        "Genome/Node", "Nodes", "Edges", "SumWeight", "MinDeg", "MaxDeg"
    );
    println!("{:-<72}", "");
    for s in &[&stats1, &stats2, &stats_ancestor] {
        println!(
            "{:<25} | {:<6} | {:<6} | {:<10} | {:<8} | {:<8}",
            s.genome, s.nodes, s.edges, s.sum, s.min_degree, s.max_degree
        );
    }
    println!("====================================================");
}
