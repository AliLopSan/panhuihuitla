
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::datastructures::genome::WeightedAdjacencyGraph;

use super::AdjacencyGraphIoError;

/// Reads a weighted undirected adjacency graph from a CSV file.
///
/// Expected columns: `source`, `target`, and `weight`.
/// Edges must be normalized (`source < target`) and unique.
pub fn read_adjacency_graph<P: AsRef<Path>>(
    path: P,
) -> Result<WeightedAdjacencyGraph, AdjacencyGraphIoError> {
    let file = File::open(path)?;
    let buffer = BufReader::new(file);

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(buffer);

    let mut records = reader.records();

    // Validate the header.
    let header = records
        .next()
        .transpose()?
        .ok_or(AdjacencyGraphIoError::InvalidHeader)?;

    if header.len() != 3
        || header.get(0) != Some("source")
        || header.get(1) != Some("target")
        || header.get(2) != Some("weight")
    {
        return Err(AdjacencyGraphIoError::InvalidHeader);
    }

    let mut graph = WeightedAdjacencyGraph::default();

    for (index, record) in records.enumerate() {
        let row = index + 2;
        let record = record?;

        if record.len() != 3 {
            return Err(AdjacencyGraphIoError::InvalidRow {
                row,
                reason: format!("expected 3 columns, found {}", record.len()),
            });
        }

        let source_gene = parse_gene_id(record.get(0).unwrap(), row, "source")?;
        let target_gene = parse_gene_id(record.get(1).unwrap(), row, "target")?;
        let weight = record
            .get(2)
            .unwrap()
            .parse::<u32>()
            .map_err(|_| AdjacencyGraphIoError::InvalidRow {
                row,
                reason: "invalid weight".to_string(),
            })?;

        if source_gene >= target_gene {
            return Err(AdjacencyGraphIoError::InvalidEdge {
                row,
                source_gene,
                target_gene,
            });
        }

        if graph
            .insert((source_gene, target_gene), weight)
            .is_some()
        {
            return Err(AdjacencyGraphIoError::DuplicateEdge {
                row,
                source_gene: source_gene,
                target_gene: target_gene,
            });
        }
    }

    Ok(graph)
}

fn parse_gene_id(
    value: &str,
    row: usize,
    column: &str,
) -> Result<u32, AdjacencyGraphIoError> {
    value
        .parse::<u32>()
        .map_err(|_| AdjacencyGraphIoError::InvalidRow {
            row,
            reason: format!("invalid {column} gene ID: '{value}'"),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn reads_valid_graph() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("graph.csv");

        fs::write(
            &path,
            concat!(
            "source,target,weight\n",
            "1,2,7\n",
            "1,3,5\n",
            "3,4,2\n",
            ),
        )
            .unwrap();

        let graph = read_adjacency_graph(&path).unwrap();

        assert_eq!(graph.len(), 3);
        assert_eq!(graph.get(&(1, 2)), Some(&7));
        assert_eq!(graph.get(&(1, 3)), Some(&5));
        assert_eq!(graph.get(&(3, 4)), Some(&2));
    }

    #[test]
    fn reads_empty_graph() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("empty.csv");

        fs::write(&path, "source,target,weight\n").unwrap();

        let graph = read_adjacency_graph(&path).unwrap();

        assert!(graph.is_empty());
    }

    #[test]
    fn rejects_missing_header() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        fs::write(&path, "").unwrap();

        assert!(matches!(
            read_adjacency_graph(&path),
            Err(AdjacencyGraphIoError::InvalidHeader)
        ));
    }

    #[test]
    fn rejects_invalid_header() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        fs::write(&path, "gene_a,gene_b,weight\n").unwrap();

        assert!(matches!(
            read_adjacency_graph(&path),
            Err(AdjacencyGraphIoError::InvalidHeader)
        ));
    }

    #[test]
    fn rejects_invalid_gene_id() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        fs::write(
            &path,
            "source,target,weight\nabc,2,5\n",
        )
            .unwrap();

        assert!(matches!(
            read_adjacency_graph(&path),
            Err(AdjacencyGraphIoError::InvalidRow { row: 2, .. })
        ));
    }

    #[test]
    fn rejects_invalid_weight() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        fs::write(
            &path,
            "source,target,weight\n1,2,heavy\n",
        )
            .unwrap();

        assert!(matches!(
            read_adjacency_graph(&path),
            Err(AdjacencyGraphIoError::InvalidRow { row: 2, .. })
        ));
    }

    #[test]
    fn rejects_non_normalized_edge() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        fs::write(
            &path,
            "source,target,weight\n4,1,3\n",
        )
            .unwrap();

        assert!(matches!(
            read_adjacency_graph(&path),
            Err(AdjacencyGraphIoError::InvalidEdge {
                source_gene: 4,
                target_gene: 1,
                ..
            })
        ));
    }

    #[test]
    fn rejects_duplicate_edges() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        fs::write(
            &path,
            concat!(
            "source,target,weight\n",
            "1,2,3\n",
            "1,2,5\n",
            ),
        )
            .unwrap();

        assert!(matches!(
            read_adjacency_graph(&path),
            Err(AdjacencyGraphIoError::DuplicateEdge { row: 3, .. })
        ));
    }
}
