
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::datastructures::genome::WeightedAdjacencyGraph;

use super::AdjacencyGraphIoError;

/// Writes a weighted undirected adjacency graph to a CSV file.
///
/// The CSV format has three columns: `source`, `target`, and `weight`.
/// Edges are sorted to ensure deterministic output.
pub fn write_adjacency_graph<P: AsRef<Path>>(
    path: P,
    graph: &WeightedAdjacencyGraph,
) -> Result<(), AdjacencyGraphIoError> {
    // Collect and sort edges for deterministic output.
    let mut edges: Vec<_> = graph.iter().collect();
    edges.sort_unstable_by_key(|(edge, _)| **edge);

    // Validate edges before creating or truncating the output file.
    for (index, ((source, target), _)) in edges.iter().enumerate() {
        if source >= target {
            return Err(AdjacencyGraphIoError::InvalidEdge {
                row: index + 2,
                source_gene: *source,
                target_gene: *target,
            });
        }
    }

    let file = File::create(path)?;
    let buffer = BufWriter::new(file);

    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(buffer);

    writer.write_record(["source", "target", "weight"])?;

    for ((source, target), weight) in edges {
        writer.write_record([
            source.to_string(),
            target.to_string(),
            weight.to_string(),
        ])?;
    }

    writer.flush()?;

    Ok(())
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    use crate::datastructures::genome::WeightedAdjacencyGraph;

    fn sample_graph() -> WeightedAdjacencyGraph {
        let mut graph = WeightedAdjacencyGraph::default();

        graph.insert((3_u32, 4_u32), 2_u32);
        graph.insert((1_u32, 3_u32), 5_u32);
        graph.insert((1_u32, 2_u32), 7_u32);

        graph
    }

    #[test]
    fn writes_header_and_sorted_edges() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("adjacency.csv");

        let graph = sample_graph();

        write_adjacency_graph(&path, &graph).unwrap();

        let contents = fs::read_to_string(path).unwrap();

        assert_eq!(
            contents,
            concat!(
            "source,target,weight\n",
            "1,2,7\n",
            "1,3,5\n",
            "3,4,2\n",
            )
        );
    }

    #[test]
    fn writes_empty_graph_with_header_only() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("empty.csv");

        let graph = WeightedAdjacencyGraph::default();

        write_adjacency_graph(&path, &graph).unwrap();

        let contents = fs::read_to_string(path).unwrap();

        assert_eq!(contents, "source,target,weight\n");
    }

    #[test]
    fn rejects_self_loop() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        let mut graph = WeightedAdjacencyGraph::default();
        graph.insert((2_u32, 2_u32), 1_u32);

        let result = write_adjacency_graph(&path, &graph);

        assert!(matches!(
            result,
            Err(AdjacencyGraphIoError::InvalidEdge {
                source_gene: 2,
                target_gene: 2,
                ..
            })
        ));

        // Validation happens before the output file is created.
        assert!(!path.exists());
    }

    #[test]
    fn rejects_non_normalized_edge() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("invalid.csv");

        let mut graph = WeightedAdjacencyGraph::default();
        graph.insert((4_u32, 1_u32), 3_u32);

        let result = write_adjacency_graph(&path, &graph);

        assert!(matches!(
            result,
            Err(AdjacencyGraphIoError::InvalidEdge {
                source_gene: 4,
                target_gene: 1,
                ..
            })
        ));

        assert!(!path.exists());
    }
}

