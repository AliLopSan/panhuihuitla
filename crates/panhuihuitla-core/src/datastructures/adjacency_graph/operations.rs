use crate::datastructures::genome::WeightedAdjacencyGraph;
use crate::io::unimog::reader::{read_unimog_file, AdjacencyGenome};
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