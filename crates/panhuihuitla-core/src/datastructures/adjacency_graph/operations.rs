/// Aggregation operations for adjacency graphs
use crate::datastructures::genome::WeightedAdjacencyGraph;
use crate::io::unimog::reader::AdjacencyGenome;

/// Combines per-genome adjacency graphs into a single weighted graph.
///
/// Each genome contributes its adjacency weights independently.
/// When genomes use `OncePerGenome` weighting, each adjacency
/// contributes at most one per genome to the combined graph.
pub fn combine_genomes_to_graph(genomes: &[AdjacencyGenome]) -> WeightedAdjacencyGraph {
    let mut combined = WeightedAdjacencyGraph::default();

    for genome in genomes {
        for (&edge, &weight) in &genome.graph {
            *combined.entry(edge).or_insert(0) += weight;
        }
    }

    combined
}
