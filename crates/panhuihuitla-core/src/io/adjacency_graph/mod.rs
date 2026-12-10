use std::io;

pub mod reader;
pub mod writer;

pub use reader::read_adjacency_graph;
pub use writer::write_adjacency_graph;

#[derive(Debug, thiserror::Error)]
pub enum AdjacencyGraphIoError {
    #[error("I/O error while processing adjacency graph: {0}")]
    Io(#[from] io::Error),

    #[error("CSV error while processing adjacency graph: {0}")]
    Csv(#[from] csv::Error),

    #[error("invalid CSV header: expected source,target,weight")]
    InvalidHeader,

    #[error("invalid row {row}: {reason}")]
    InvalidRow {
        row: usize,
        reason: String,
    },

    #[error(
        "invalid undirected edge at row {row}: expected source < target, got ({source_gene}, {target_gene})"
    )]
    InvalidEdge {
        row: usize,
        source_gene: u32,
        target_gene: u32,
    },

    #[error("duplicate edge ({source_gene}, {target_gene}) at row {row}")]
    DuplicateEdge {
        row: usize,
        source_gene: u32,
        target_gene: u32,
    },
}


#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    use crate::datastructures::genome::WeightedAdjacencyGraph;

    #[test]
    fn round_trip_preserves_graph() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("round_trip.csv");

        // Build a graph.
        let mut original = WeightedAdjacencyGraph::default();
        original.insert((1_u32, 2_u32), 5_u32);
        original.insert((1_u32, 4_u32), 3_u32);
        original.insert((2_u32, 3_u32), 8_u32);
        original.insert((3_u32, 5_u32), 2_u32);

        // Write it to CSV.
        write_adjacency_graph(&path, &original).unwrap();

        // Read it back.
        let reconstructed = read_adjacency_graph(&path).unwrap();

        // Verify that nothing was lost or changed.
        assert_eq!(original, reconstructed);
    }
}
