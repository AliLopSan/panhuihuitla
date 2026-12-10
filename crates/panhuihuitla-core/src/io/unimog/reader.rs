use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashSet;

use crate::model::{IntegrityError, WeightedAdjacencyGraph};

#[derive(Debug, Clone)]
pub struct AdjacencyGenome {
    pub genome_id: String,
    pub graph: WeightedAdjacencyGraph,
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
pub fn accumulate_generalized_adjacencies(
    seq: &[u32],
    graph: &mut WeightedAdjacencyGraph,
    window_size: usize,
) -> Result<(), UnimogError> {
    if window_size < 2 {
        return Err(UnimogError::InvalidWindowSize {
            size: window_size,
        });
    }

    for window in seq.windows(window_size) {
        // Keep only the first occurrence of each gene in this window.
        let mut seen = HashSet::with_capacity(window.len());

        let unique_genes: Vec<u32> = window
            .iter()
            .copied()
            .filter(|gene| seen.insert(*gene))
            .collect();

        // Generate all distinct undirected gene pairs.
        for i in 0..unique_genes.len() {
            for j in (i + 1)..unique_genes.len() {
                let u = unique_genes[i];
                let v = unique_genes[j];

                let edge = if u < v { (u, v) } else { (v, u) };

                *graph.entry(edge).or_insert(0) += 1;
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

/// Parses a UNIMOG file into a vector of weighted adjacency genomes.
pub fn parse_unimog_reader<R: BufRead>(
    reader: R,
    window_size: usize,
) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    if window_size < 2 {
        return Err(UnimogError::InvalidWindowSize {
            size: window_size,
        });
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
            accumulate_generalized_adjacencies(
                &seq,
                &mut current_graph,
                window_size,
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
}