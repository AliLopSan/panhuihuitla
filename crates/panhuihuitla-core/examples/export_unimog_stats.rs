use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::Instant;

use panhuihuitla_core::io::unimog::reader::{read_unimog_file, AdjacencyGenome};
use panhuihuitla_core::tools::component::TopologicalExplorer;
use rustc_hash::FxHashMap;

struct GenomeStats {
    genome: String,
    nodes: usize,
    edges: usize,
    components: usize,
    sum: u64,
    min_degree: usize,
    max_degree: usize,
    avg_degree: f64,
    min_weight: u32,
    max_weight: u32,
    avg_weight: f64,
}

/// Builds an undirected adjacency list from `ag.graph` so `TopologicalExplorer`
/// can find connected components.
fn build_undirected_adj_list(ag: &AdjacencyGenome) -> FxHashMap<u32, Vec<(u32, usize)>> {
    let mut adj: FxHashMap<u32, Vec<(u32, usize)>> = FxHashMap::default();

    for (&(u, v), &w) in &ag.graph {
        let weight_usize = w as usize;

        let u_neighbors = adj.entry(u).or_insert_with(Vec::new);
        u_neighbors.push((v, weight_usize));

        let v_neighbors = adj.entry(v).or_insert_with(Vec::new);
        v_neighbors.push((u, weight_usize));
    }

    adj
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

    let adj_list = build_undirected_adj_list(ag);
    let explorer = TopologicalExplorer::new(adj_list, false);
    let found_components = explorer.extract_components();
    let components = found_components.len();

    GenomeStats {
        genome: ag.genome_id.clone(),
        nodes,
        edges,
        components,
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

fn find_unimog_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext.eq_ignore_ascii_case("unimog") || ext.eq_ignore_ascii_case("txt") {
                    files.push(path);
                }
            }
        }
    }
    files.sort();
    Ok(files)
}

fn main() {
    let mut args = env::args().skip(1);

    let input_dir = match args.next() {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/genomes/genomes_tree3/"),
    };

    let output_csv = match args.next() {
        Some(out) => PathBuf::from(out),
        None => PathBuf::from("results/unimog_stats_tree_3.csv"),
    };

    if let Some(parent) = output_csv.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    let genome_files = match find_unimog_files(&input_dir) {
        Ok(f) => f,
        Err(err) => {
            eprintln!("Failed to read directory {}: {err}", input_dir.display());
            process::exit(1);
        }
    };

    if genome_files.is_empty() {
        eprintln!("No .unimog or .txt files found in {}", input_dir.display());
        process::exit(1);
    }

    let out_file = match File::create(&output_csv) {
        Ok(f) => f,
        Err(err) => {
            eprintln!("Failed to create {}: {err}", output_csv.display());
            process::exit(1);
        }
    };
    let mut writer = BufWriter::new(out_file);

    writeln!(
        writer,
        "genome,nodes,edges,components,sum,min degree,max degree,average degree,min weight,max weight,average weight"
    )
        .expect("Failed to write CSV header");

    let start = Instant::now();
    let mut total_genomes = 0;

    for file_path in &genome_files {
        match read_unimog_file(file_path,2) {
            Ok(genomes) => {
                for ag in &genomes {
                    let s = compute_stats(ag);
                    writeln!(
                        writer,
                        "{},{},{},{},{},{},{},{:.4},{},{},{:.4}",
                        escape_csv(&s.genome),
                        s.nodes,
                        s.edges,
                        s.components,
                        s.sum,
                        s.min_degree,
                        s.max_degree,
                        s.avg_degree,
                        s.min_weight,
                        s.max_weight,
                        s.avg_weight
                    )
                        .expect("Failed to write CSV row");
                    total_genomes += 1;
                }
            }
            Err(err) => {
                eprintln!("Warning: skipping {} ({err})", file_path.display());
            }
        }
    }

    writer.flush().expect("Failed to flush CSV output");
    println!(
        "Exported stats for {total_genomes} genome(s) across {} file(s) to {} in {:.2?}",
        genome_files.len(),
        output_csv.display(),
        start.elapsed()
    );
}