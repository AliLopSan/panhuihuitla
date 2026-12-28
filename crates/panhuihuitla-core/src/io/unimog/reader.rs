use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use crate::model::{IntegrityError, WeightedAdjacencyGraph};

#[derive(Debug, Clone)]
pub struct AdjacencyGenome {
    pub genome_id: String,
    pub graph: WeightedAdjacencyGraph,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjacencyWeighting {
    PerWindow,
    OncePerGenome,
}

#[derive(Debug, thiserror::Error)]
pub enum UnimogError {
    #[error("I/O error reading UNIMOG stream: {0}")]
    Io(#[from] io::Error),

    #[error("line {line}: chromosome data appeared before any '>GenomeName' header")]
    OrphanChromosome { line: usize },

    #[error("line {line}: genome header '>' cannot be empty")]
    EmptyGenomeName { line: usize },

    #[error("line {line}: chromosome must end with '|' or ')'")]
    MissingTerminator { line: usize },

    #[error("line {line}: chromosome contains no markers before terminator")]
    EmptyChromosome { line: usize },

    #[error("line {line}: invalid marker token '{token}'")]
    InvalidMarker { line: usize, token: String },

    #[error("line {line}: path constraint violated in genome '{genome}'")]
    PathViolation { line: usize, genome: String },

    #[error("integrity check failed for genome '{genome}': {source}")]
    Integrity {
        genome: String,
        #[source]
        source: IntegrityError,
    },
    #[error("window size must be at least 2, received {size}")]
    InvalidWindowSize { size: usize },
}

/// Adds weighted generalized adjacencies from a chromosome sequence.
///
/// Each sliding window contributes at most one increment to each
/// undirected edge, even if a gene occurs multiple times in the window.
/// Adds weighted generalized adjacencies from a chromosome sequence.
pub fn accumulate_generalized_adjacencies(
    seq: &[u32],
    graph: &mut WeightedAdjacencyGraph,
    window_size: usize,
) -> Result<(), UnimogError> {
    accumulate_generalized_adjacencies_with_weighting(
        seq,
        graph,
        window_size,
        AdjacencyWeighting::PerWindow,
    )
}

/// Adds each generalized adjacency at most once per genome.
///
/// The graph must be shared across all chromosomes belonging to the
/// same genome and reset when a new genome is encountered.
pub fn accumulate_generalized_adjacencies_once_per_genome(
    seq: &[u32],
    graph: &mut WeightedAdjacencyGraph,
    window_size: usize,
) -> Result<(), UnimogError> {
    accumulate_generalized_adjacencies_with_weighting(
        seq,
        graph,
        window_size,
        AdjacencyWeighting::OncePerGenome,
    )
}

/// Shared implementation for generalized adjacency accumulation.
fn accumulate_generalized_adjacencies_with_weighting(
    seq: &[u32],
    graph: &mut WeightedAdjacencyGraph,
    window_size: usize,
    weighting: AdjacencyWeighting,
) -> Result<(), UnimogError> {
    if window_size < 2 {
        return Err(UnimogError::InvalidWindowSize { size: window_size });
    }

    for window in seq.windows(window_size) {
        let mut seen = HashSet::with_capacity(window.len());

        let unique_genes: Vec<u32> = window
            .iter()
            .copied()
            .filter(|gene| seen.insert(*gene))
            .collect();

        for i in 0..unique_genes.len() {
            for j in (i + 1)..unique_genes.len() {
                let u = unique_genes[i];
                let v = unique_genes[j];

                let edge = if u < v { (u, v) } else { (v, u) };

                match weighting {
                    AdjacencyWeighting::PerWindow => {
                        *graph.entry(edge).or_insert(0) += 1;
                    }
                    AdjacencyWeighting::OncePerGenome => {
                        graph.entry(edge).or_insert(1);
                    }
                }
            }
        }
    }

    Ok(())
}

/// /// Reads a .unimog file and builds generalized adjacency genomes.
pub fn read_unimog_file<P: AsRef<Path>>(
    path: P,
    window_size: usize,
) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    parse_unimog_reader(reader, window_size)
}
/// Reads a .unimog file, every genome contributes 1 to adjacencies
pub fn read_unimog_file_once_per_genome<P: AsRef<Path>>(
    path: P,
    window_size: usize,
) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    parse_unimog_reader_once_per_genome(reader, window_size)
}

/// Parses a single chromosome segment ending in `|` or `)`.
fn parse_chromosome_segment(segment: &str, line_num: usize) -> Result<Vec<u32>, UnimogError> {
    let markers_str = segment
        .strip_suffix('|')
        .or_else(|| segment.strip_suffix(')'))
        .map(str::trim_end)
        .ok_or(UnimogError::MissingTerminator { line: line_num })?;

    if markers_str.is_empty() {
        return Err(UnimogError::EmptyChromosome { line: line_num });
    }

    let mut seq: Vec<u32> = Vec::new();
    for token in markers_str.split_whitespace() {
        let gene = parse_unsigned_marker(token, line_num)?;
        if seq.last() != Some(&gene) {
            seq.push(gene);
        }
    }

    Ok(seq)
}

/// Parses a signed or unsigned positive integer token into its `u32` magnitude.
fn parse_unsigned_marker(token: &str, line: usize) -> Result<u32, UnimogError> {
    let digits = token
        .strip_prefix('+')
        .or_else(|| token.strip_prefix('-'))
        .unwrap_or(token);

    let val: u32 = digits.parse().map_err(|_| UnimogError::InvalidMarker {
        line,
        token: token.to_string(),
    })?;

    Ok(val)
}

pub fn parse_unimog_reader<R: BufRead>(
    reader: R,
    window_size: usize,
) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    parse_unimog_reader_with_weighting(reader, window_size, AdjacencyWeighting::PerWindow)
}

pub fn parse_unimog_reader_once_per_genome<R: BufRead>(
    reader: R,
    window_size: usize,
) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    parse_unimog_reader_with_weighting(reader, window_size, AdjacencyWeighting::OncePerGenome)
}

/// Parses a UNIMOG file into a vector of weighted adjacency genomes.
pub fn parse_unimog_reader_with_weighting<R: BufRead>(
    reader: R,
    window_size: usize,
    weighting: AdjacencyWeighting,
) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    if window_size < 2 {
        return Err(UnimogError::InvalidWindowSize { size: window_size });
    }

    let mut results = Vec::new();
    let mut current_id: Option<String> = None;
    let mut current_graph = WeightedAdjacencyGraph::default();

    for (idx, line_result) in reader.lines().enumerate() {
        let line_num = idx + 1;
        let raw_line = line_result?;
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }

        // Branch 1: Genome Header (`>GenomeName`)
        if let Some(rest) = line.strip_prefix('>') {
            let name = rest.trim();
            if name.is_empty() {
                return Err(UnimogError::EmptyGenomeName { line: line_num });
            }

            // Flush previous genome if exists
            if let Some(id) = current_id.take() {
                results.push(AdjacencyGenome {
                    genome_id: id,
                    graph: std::mem::take(&mut current_graph),
                });
            }
            current_id = Some(name.to_string());
            continue;
        }

        // Branch 2: Chromosome Line
        let Some(_id) = current_id.as_ref() else {
            return Err(UnimogError::OrphanChromosome { line: line_num });
        };

        if !line.ends_with('|') && !line.ends_with(')') {
            return Err(UnimogError::MissingTerminator { line: line_num });
        }

        for raw_segment in line.split_inclusive(['|', ')']) {
            let segment = raw_segment.trim();
            if segment.is_empty() {
                continue;
            }

            // Parse segment, strip signs, collapse consecutive duplicates
            let seq = parse_chromosome_segment(segment, line_num)?;

            // Accumulate weighted adjacencies using sliding window of size n
            accumulate_generalized_adjacencies_with_weighting(
                &seq,
                &mut current_graph,
                window_size,
                weighting,
            )?;
        }
    }

    // Flush final genome
    if let Some(id) = current_id {
        results.push(AdjacencyGenome {
            genome_id: id,
            graph: current_graph,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generalized_adjacency_with_window_size_two() {
        let seq = vec![1, 2, 3, 2];
        let mut graph = WeightedAdjacencyGraph::default();

        accumulate_generalized_adjacencies(&seq, &mut graph, 2).unwrap();

        let mut expected = WeightedAdjacencyGraph::default();
        expected.insert((1_u32, 2_u32), 1_u32);
        expected.insert((2_u32, 3_u32), 2_u32);

        assert_eq!(graph, expected);

        assert_eq!(graph, expected);
    }

    #[test]
    fn generalized_adjacency_with_larger_window() {
        let seq = vec![1, 2, 3, 4];
        let mut graph = WeightedAdjacencyGraph::default();

        accumulate_generalized_adjacencies(&seq, &mut graph, 3).unwrap();

        let mut expected = WeightedAdjacencyGraph::default();
        expected.insert((1_u32, 2_u32), 1_u32);
        expected.insert((1_u32, 3_u32), 1_u32);
        expected.insert((2_u32, 3_u32), 2_u32);
        expected.insert((2_u32, 4_u32), 1_u32);
        expected.insert((3_u32, 4_u32), 1_u32);

        assert_eq!(graph, expected);
    }

    #[test]
    fn repeated_genes_are_counted_once_per_window() {
        let seq = vec![1, 2, 1];
        let mut graph = WeightedAdjacencyGraph::default();

        accumulate_generalized_adjacencies(&seq, &mut graph, 3).unwrap();

        let mut expected = WeightedAdjacencyGraph::default();
        expected.insert((1_u32, 2_u32), 1_u32);

        assert_eq!(graph, expected);
    }

    #[test]
    fn invalid_window_size_returns_error() {
        let seq = vec![1, 2, 3];
        let mut graph = WeightedAdjacencyGraph::default();

        let result = accumulate_generalized_adjacencies(&seq, &mut graph, 1);

        assert!(matches!(
            result,
            Err(UnimogError::InvalidWindowSize { size: 1 })
        ));
    }

    #[test]
    fn sequence_shorter_than_window_produces_no_edges() {
        let seq = vec![1, 2];
        let mut graph = WeightedAdjacencyGraph::default();

        accumulate_generalized_adjacencies(&seq, &mut graph, 3).unwrap();

        assert!(graph.is_empty());
    }

    #[test]
    fn adjacency_contributes_once_per_genome() {
        let mut graph = WeightedAdjacencyGraph::default();

        // Same adjacency appears in multiple windows.
        let seq = vec![1, 2, 3, 1, 2, 4];

        accumulate_generalized_adjacencies_once_per_genome(&seq, &mut graph, 2).unwrap();

        assert_eq!(graph.get(&(1, 2)), Some(&1));
    }

    #[test]
    fn adjacency_contributes_once_across_chromosomes() {
        let mut graph = WeightedAdjacencyGraph::default();

        // Simulate two chromosomes belonging to the same genome.
        accumulate_generalized_adjacencies_once_per_genome(&[1, 2, 3], &mut graph, 2).unwrap();

        accumulate_generalized_adjacencies_once_per_genome(&[1, 2, 4], &mut graph, 2).unwrap();

        assert_eq!(graph.get(&(1, 2)), Some(&1));
        assert_eq!(graph.get(&(2, 3)), Some(&1));
        assert_eq!(graph.get(&(2, 4)), Some(&1));
    }

    #[test]
    fn different_genomes_contribute_independently() {
        let mut genome_a = WeightedAdjacencyGraph::default();
        let mut genome_b = WeightedAdjacencyGraph::default();

        accumulate_generalized_adjacencies_once_per_genome(&[1, 2, 3], &mut genome_a, 2).unwrap();

        accumulate_generalized_adjacencies_once_per_genome(&[1, 2, 4], &mut genome_b, 2).unwrap();

        assert_eq!(genome_a.get(&(1, 2)), Some(&1));
        assert_eq!(genome_b.get(&(1, 2)), Some(&1));
    }
}
