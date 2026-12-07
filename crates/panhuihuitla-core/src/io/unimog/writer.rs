use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use crate::model::{IntegrityError, WeightedAdjacencyGraph};

use crate::datastructures::genome::Genome;
use crate::datastructures::pangenome::Pangenome;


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

/// Writes a pangenome to a UNIMOG file.
pub fn write_unimog_file<P: AsRef<Path>>(
    file_path: P,
    pangenome: &Pangenome,
) -> Result<(), UnimogError> {
    let file = File::create(file_path)?;
    let writer = BufWriter::new(file);

    write_unimog_writer(writer, pangenome)
}

/// Writes a pangenome to any writer implementing `Write`.
///
/// This also makes it easy to test serialization without creating files.
pub fn write_unimog_writer<W: Write>(
    mut writer: W,
    pangenome: &Pangenome,
) -> Result<(), UnimogError> {

    for genome in pangenome.genomes() {

        let label = format!(
            "{}_{}",
            pangenome.id(),
            genome.genome_id
        );

        writeln!(writer, ">{label}")?;

        let sequences = get_genome_path_sequences(genome)?;

        for sequence in sequences {
            let as_string = sequence
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(" ");

            write!(writer, " {as_string} |")?;
        }

        writeln!(writer)?;
    }

    writer.flush()?;

    Ok(())
}

fn get_genome_path_sequences(
    genome: &Genome,
) -> Result<Vec<Vec<u32>>, UnimogError> {

    let mut sequences = Vec::new();
    let mut visited = rustc_hash::FxHashSet::default();

    // First, traverse paths from their registered heads.
    let mut heads: Vec<u32> = genome.heads.iter().copied().collect();
    heads.sort_unstable();

    for head in heads {
        if visited.contains(&head) {
            continue;
        }

        let node_id = genome.gene_to_id[&head];
        let path = genome.get_path_from_node(node_id);
        let sequence = path.get_sequence(&genome.nodes);

        visited.extend(sequence.iter().copied());
        sequences.push(sequence);
    }

    // Recover any remaining genes.
    // These should be isolated nodes not registered in heads.
    let mut remaining_genes: Vec<u32> =
        genome.gene_set.iter().copied().collect();

    remaining_genes.sort_unstable();

    for gene in remaining_genes {
        if visited.contains(&gene) {
            continue;
        }

        let node_id = genome.gene_to_id[&gene];
        let path = genome.get_path_from_node(node_id);
        let sequence = path.get_sequence(&genome.nodes);

        visited.extend(sequence.iter().copied());
        sequences.push(sequence);
    }

    Ok(sequences)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_write_unimog_basic() {
        let mut genome = Genome::new("1");

        assert!(genome.add_path_sequence(&[1, 2, 3]));
        assert!(genome.add_path_sequence(&[5, 6]));
        assert!(genome.add_single_gene_path(9));

        let pan = Pangenome::new("P1", vec![genome]);

        let mut output = Vec::new();

        write_unimog_writer(&mut output, &pan)
            .expect("Writing should succeed");

        let output = String::from_utf8(output).unwrap();

        assert_eq!(
            output,
            ">P1_1\n 1 2 3 | 5 6 | 9 |\n"
        );
    }
}