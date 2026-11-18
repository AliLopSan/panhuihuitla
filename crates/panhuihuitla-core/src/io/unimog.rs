//! Input and Output Parsing for UNIMOG

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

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
}

/// Adds weighted undirected adjacencies from a single chromosome sequence into the graph.
pub fn accumulate_adjacencies(seq: &[u32], graph: &mut WeightedAdjacencyGraph) {
    if seq.len() < 2 {
        return; // Single-gene chromosomes have no pairs
    }

    for window in seq.windows(2) {
        let u = window[0];
        let v = window[1];

        if u == v {
            continue; // Safety check, though deduplication prevents this
        }

        // Normalize order: a < b
        let edge = if u < v { (u, v) } else { (v, u) };

        *graph.entry(edge).or_insert(0) += 1;
    }
}

/// Reads a .unimog file
pub fn read_unimog_file<P: AsRef<Path>>(path: P) -> Result<Vec<AdjacencyGenome>, UnimogError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    parse_unimog_reader(reader)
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

    if val == 0 {
        return Err(UnimogError::InvalidMarker {
            line,
            token: token.to_string(),
        });
    }

    Ok(val)
}

/// Parses a UNIMOG file into a vector of weighted adjacency genomes.
pub fn parse_unimog_reader<R: BufRead>(reader: R) -> Result<Vec<AdjacencyGenome>, UnimogError> {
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

            // Accumulate weighted adjacencies using sliding window of size 2
            accumulate_adjacencies(&seq, &mut current_graph);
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
    use std::io::Cursor;

    #[test]
    fn test_accumulate_adjacencies_normalization_and_signs() {
        let mut graph = WeightedAdjacencyGraph::default();
        // Sequence with signs and consecutive duplicates: 1 -2 2 3
        // Should normalize to edges (1, 2) and (2, 3)
        let seq = vec![1, 2, 2, 3];
        accumulate_adjacencies(&seq, &mut graph);

        assert_eq!(graph.get(&(1, 2)), Some(&1));
        assert_eq!(graph.get(&(2, 3)), Some(&1));
        assert_eq!(graph.len(), 2);
    }

    #[test]
    fn test_parse_unimog_adjacency_reader_basic() {
        let input = "\
>TestGenome
1 -2 3 | 3 -4 5 )
";
        let genomes = parse_unimog_reader(Cursor::new(input)).expect("Should parse successfully");
        assert_eq!(genomes.len(), 1);

        let g = &genomes[0];
        assert_eq!(g.genome_id, "TestGenome");

        // Chromosome 1: [1, 2, 3] -> edges (1,2):1, (2,3):1
        // Chromosome 2: [3, 4, 5] -> edges (3,4):1, (4,5):1
        assert_eq!(g.graph.get(&(1, 2)), Some(&1));
        assert_eq!(g.graph.get(&(2, 3)), Some(&1));
        assert_eq!(g.graph.get(&(3, 4)), Some(&1));
        assert_eq!(g.graph.get(&(4, 5)), Some(&1));
    }

    #[test]
    fn test_parse_unimog_adjacency_paralogs_frequency() {
        let input = "\
>ParalogGenome
1 2 1 -2 |
";
        let genomes = parse_unimog_reader(Cursor::new(input)).expect("Should parse successfully");
        let g = &genomes[0];

        // Sequence: 1, 2, 1, 2
        // Windows: (1,2), (2,1)->(1,2), (1,2)
        // Total frequency for (1, 2) should be 3
        assert_eq!(g.graph.get(&(1, 2)), Some(&3));
    }
}