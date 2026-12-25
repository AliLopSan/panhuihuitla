use fixedbitset::FixedBitSet;
use std::path::Path;

use crate::datastructures::adjacency_index::{AdjacencyIndex, canonical_pair};
use crate::io::adjacency_index::for_each_row;

#[derive(Debug, thiserror::Error)]
pub enum EncodingError {
    #[error("I/O error during adjacency encoding")]
    Io(#[from] std::io::Error),

    #[error("Adjacency ({edge_source}, {edge_target}) is missing from the global index")]
    UnindexedEdge { edge_source: u32, edge_target: u32 },
}

/// Iterates through every input file and collects
/// all unique candidate edges.
pub fn build_global_index<P: AsRef<Path>>(paths: &[P]) -> Result<AdjacencyIndex, EncodingError> {
    let mut edges = Vec::new();

    for path in paths {
        for_each_row(path, |row| {
            if row.source != row.target && row.weight > 0 {
                edges.push(canonical_pair(row.source, row.target));
            }
        })?;
    }

    Ok(AdjacencyIndex::from_edges(edges))
}

pub fn encode_file(
    path: impl AsRef<Path>,
    index: &AdjacencyIndex,
) -> Result<FixedBitSet, EncodingError> {
    let mut bits = FixedBitSet::with_capacity(index.len());

    let mut unindexed_edge = None;

    for_each_row(path, |row| {
        if row.source == row.target || row.weight == 0 {
            return;
        }

        match index.index_of(row.source, row.target) {
            Some(position) => {
                bits.insert(position);
            }
            None => {
                unindexed_edge = Some((row.source, row.target));
            }
        }
    })?;

    if let Some((source, target)) = unindexed_edge {
        return Err(EncodingError::UnindexedEdge {
            edge_source: source,
            edge_target: target,
        });
    }

    Ok(bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::tempdir;

    /// Creates a temporary adjacency file.
    fn write_test_file(directory: &Path, filename: &str, contents: &str) -> PathBuf {
        let path = directory.join(filename);
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn builds_global_index_from_multiple_csv_files() {
        let directory = tempfile::tempdir().unwrap();

        let file_a = directory.path().join("genome_a.csv");
        let file_b = directory.path().join("genome_b.csv");

        std::fs::write(
            &file_a,
            "\
source,target,weight
4,949,1
4,950,1
4,2616,1
",
        )
        .unwrap();

        std::fs::write(
            &file_b,
            "\
source,target,weight
4,949,2
5,100,1
5,100,3
",
        )
        .unwrap();

        let paths = vec![file_a.clone(), file_b.clone()];

        let index = build_global_index(&paths).unwrap();

        assert_eq!(index.len(), 4);

        assert_eq!(index.index_of(4, 949), Some(0));
        assert_eq!(index.index_of(4, 950), Some(1));
        assert_eq!(index.index_of(4, 2616), Some(2));
        assert_eq!(index.index_of(5, 100), Some(3));
    }

    #[test]
    fn encodes_individual_csv_files_using_global_index() {
        let directory = tempfile::tempdir().unwrap();

        let file_a = directory.path().join("genome_a.csv");
        let file_b = directory.path().join("genome_b.csv");

        std::fs::write(
            &file_a,
            "\
source,target,weight
4,949,1
4,950,1
4,2616,1
",
        )
        .unwrap();

        std::fs::write(
            &file_b,
            "\
source,target,weight
4,949,1
5,100,1
",
        )
        .unwrap();

        let paths = vec![file_a.clone(), file_b.clone()];

        let index = build_global_index(&paths).unwrap();

        let bits_a = encode_file(&file_a, &index).unwrap();
        let bits_b = encode_file(&file_b, &index).unwrap();

        assert_eq!(bits_a.ones().collect::<Vec<_>>(), vec![0, 1, 2]);

        assert_eq!(bits_b.ones().collect::<Vec<_>>(), vec![0, 3]);

        assert_eq!(bits_a.len(), 4);
        assert_eq!(bits_b.len(), 4);
    }

    #[test]
    fn handles_empty_adjacency_file() {
        let directory = tempdir().unwrap();

        let file = write_test_file(directory.path(), "empty.csv", "source,target,weight\n");

        let index = AdjacencyIndex::from_edges([(1, 2), (3, 4)]);

        let bits = encode_file(&file, &index).unwrap();

        assert_eq!(bits.len(), index.len());
        assert!(bits.ones().next().is_none());
    }

    #[test]
    fn rejects_file_without_csv_header() {
        let directory = tempdir().unwrap();

        let file = write_test_file(directory.path(), "empty.csv", "");

        let index = AdjacencyIndex::from_edges([(1, 2)]);

        let result = encode_file(&file, &index);

        assert!(matches!(
            result,
            Err(EncodingError::Io(error))
                if error.kind() == std::io::ErrorKind::InvalidData
        ));
    }

    #[test]
    fn rejects_invalid_csv_header() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("invalid.csv");

        std::fs::write(
            &file,
            "\
source,target,frequency
4,949,1
",
        )
        .unwrap();

        let result = build_global_index(&[file]);

        assert!(matches!(
            result,
            Err(EncodingError::Io(error))
                if error.kind() == std::io::ErrorKind::InvalidData
        ));
    }

    #[test]
    fn propagates_io_errors() {
        let directory = tempdir().unwrap();

        let missing_file = directory.path().join("missing.txt");

        let result = build_global_index(&[missing_file]);

        assert!(matches!(result, Err(EncodingError::Io(_))));
    }
}
