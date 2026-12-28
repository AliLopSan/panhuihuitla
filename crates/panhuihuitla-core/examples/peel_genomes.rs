use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, Instant};

use panhuihuitla_core::datastructures::genome::WeightedAdjacencyGraph;
use panhuihuitla_core::io::unimog::reader::{AdjacencyGenome, read_unimog_file};
use panhuihuitla_core::io::unimog::writer::write_unimog_file;
use panhuihuitla_core::peeling::pipeline::run_mst_inference;
use panhuihuitla_core::tools::id_pool::GlobalIDPool;

const RUN_DATE: &str = "2026-12-07";

struct SummaryRecord {
    organism: String,
    num_genes: usize,
    num_genomes: usize,
    num_core_genes: usize,
    inference_duration: Duration,
}

fn find_unimog_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        if let Some(filename) = path.file_name().and_then(|s| s.to_str()) {
            let filename_lower = filename.to_ascii_lowercase();

            if filename_lower.ends_with(".unimog") || filename_lower.ends_with(".unimog.txt") {
                files.push(path);
            }
        }
    }

    files.sort();
    Ok(files)
}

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

fn process_single_file(
    input_path: &Path,
    output_path: &Path,
    id_pool: &mut GlobalIDPool,
) -> Result<SummaryRecord, String> {
    let filename = input_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("Invalid input filename {}", input_path.display()))?;

    let filename_lower = filename.to_ascii_lowercase();

    let organism = if filename_lower.ends_with(".unimog.txt") {
        &filename[..filename.len() - ".unimog.txt".len()]
    } else if filename_lower.ends_with(".unimog") {
        &filename[..filename.len() - ".unimog".len()]
    } else {
        return Err(format!("Unsupported UNIMOG filename: {filename}"));
    }
    .to_string();

    let genomes = read_unimog_file(input_path, 2)
        .map_err(|err| format!("Failed to read unimog file {}: {err}", input_path.display()))?;

    if genomes.is_empty() {
        return Err(format!("No genomes found in {}", input_path.display()));
    }

    let combined = combine_genomes_to_graph(&genomes);

    if combined.is_empty() {
        return Err(format!(
            "Empty adjacency graph for {}",
            input_path.display()
        ));
    }
    let inference_start = Instant::now();
    let pangenome = run_mst_inference(&combined, &organism, id_pool)?;
    let inference_elapsed = inference_start.elapsed();

    let out_file_path = output_path.join(format!("{organism}_peeled.unimog"));
    write_unimog_file(&out_file_path, &pangenome)
        .map_err(|err| format!("Failed writing {}: {err}", out_file_path.display()))?;

    Ok(SummaryRecord {
        organism,
        num_genes: pangenome.total_gene_count(),
        num_genomes: pangenome.len(),
        num_core_genes: pangenome.core().len(),
        inference_duration: inference_start.elapsed(),
    })
}

fn write_summary_csv(csv_path: &Path, records: &[SummaryRecord]) -> Result<(), String> {
    let file = File::create(csv_path)
        .map_err(|err| format!("Failed to create csv file {}: {}", csv_path.display(), err))?;
    let mut wtr = BufWriter::new(file);

    writeln!(
        wtr,
        "organism,num_genes,num_genomes,num_core_genes,inference_time_sec"
    )
    .map_err(|err| format!("Failed to write csv header {err}"))?;

    for rec in records {
        writeln!(
            wtr,
            "{},{},{},{},{:.2}",
            rec.organism,
            rec.num_genes,
            rec.num_genomes,
            rec.num_core_genes,
            rec.inference_duration.as_secs_f64()
        )
        .map_err(|err| format!("Failed to write csv row for {} {err}", rec.organism))?;
    }

    wtr.flush()
        .map_err(|err| format!("Failed to flush csv file {err}"))?;
    Ok(())
}

fn main() -> Result<(), String> {
    let input_dir = env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/genomes/genomes_tree3/")
    });

    let results_dir = PathBuf::from("results/inference/2026-12-07/tree_3/");
    fs::create_dir_all(&results_dir)
        .map_err(|err| format!("Failed to create results directory {err}"))?;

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

    let mut records = Vec::with_capacity(genome_files.len());

    for file in &genome_files {
        let mut id_pool = GlobalIDPool::new(0);
        match process_single_file(file, &results_dir, &mut id_pool) {
            Ok(record) => {
                println!(
                    "{}:{} genomes, {} core genes in {}",
                    record.organism,
                    record.num_genomes,
                    record.num_core_genes,
                    record.inference_duration.as_secs_f64()
                );
                records.push(record);
            }
            Err(err) => {
                eprintln!("Warning: skipping {}: ({err})", file.display());
            }
        }
    }
    let csv_dir = PathBuf::from("results/inference/2026-12-07/");
    let csv_path = csv_dir.join("tree_3_peeling_summary.csv");
    write_summary_csv(&csv_path, &records)?;
    println!("Finished writing results to {}", csv_path.display());
    println!("--------------\n Done :) \n --------------");
    Ok(())
}
