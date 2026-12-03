use rustc_hash::FxHashMap;

use crate::datastructures::{
    Genome,
    Pangenome,
    WeightedAdjacencyGraph,
};

use crate::tools::GlobalIDPool;

pub type ResidualGraph = FxHashMap<(u32, u32), i64>;

pub fn build_residuals(
    source: &WeightedAdjacencyGraph,
    pangenome: &Pangenome,
) -> ResidualGraph {
    let endogenous_weights = pangenome.compute_weighted_adjacencies();
    let mut residuals = ResidualGraph::default();

    for (&(u, v), &source_weight) in source {
        // Ignore self-loops.
        if u == v {
            continue;
        }

        let edge = if u <= v { (u, v) } else { (v, u) };

        let endogenous_weight = endogenous_weights
            .get(&edge)
            .copied()
            .unwrap_or(0);

        let residual =
            i64::from(source_weight) - i64::from(endogenous_weight);

        residuals.insert(edge, residual);
    }

    residuals
}

pub fn build_sorted_residuals(
    source: &WeightedAdjacencyGraph,
    pangenome: &Pangenome,
) -> Vec<((u32, u32), i64)> {
    let residuals = build_residuals(source, pangenome);

    let mut sorted_residuals: Vec<_> = residuals
        .into_iter()
        .filter(|(_, weight)| *weight > 0)
        .collect();

    // Descending weight, then ascending edge for deterministic ties.
    sorted_residuals.sort_by(
        |(edge_a, weight_a), (edge_b, weight_b)| {
            weight_b
                .cmp(weight_a)
                .then_with(|| edge_a.cmp(edge_b))
        },
    );

    sorted_residuals
}
fn is_head_or_tail(genome: &Genome, gene: u32) -> bool {
    genome.heads.contains(&gene) || genome.tails.contains(&gene)
}

fn can_safely_add_edge(genome: &Genome, u: u32, v: u32) -> bool {
    if u == v {
        return false;
    }

    let has_u = genome.gene_set.contains(&u);
    let has_v = genome.gene_set.contains(&v);

    // Neither gene is in this genome: safe to add as a new adjacency/path.
    if !has_u && !has_v {
        return true;
    }

    if has_u && has_v{
        return false;
    }

    // For whichever gene(s) already exist in the genome, each must be a head or tail.
    let u_ok = !has_u || is_head_or_tail(genome, u);
    let v_ok = !has_v || is_head_or_tail(genome, v);

    u_ok && v_ok
}

fn find_slack(
    pangenome: &Pangenome,
    edge: (u32, u32),
) -> Vec<usize> {
    let mut slack = Vec::new();
    let (u, v) = edge;

    for (index, genome) in pangenome.genomes().iter().enumerate() {
        if can_safely_add_edge(genome, u, v) {
            slack.push(index);
        }
    }

    slack
}

fn new_genome_with_edge(
    edge: (u32, u32),
    id_pool: &mut GlobalIDPool,
) -> Result<Genome, String> {
    let genome_id = id_pool.get_next_id().to_string();

    let mut genome = Genome::new(genome_id);

    if !genome.add_edge(edge.0, edge.1) {
        return Err(format!(
            "Failed to create a genome with edge {:?}",
            edge
        ));
    }

    Ok(genome)
}

pub fn refine(
    source: &WeightedAdjacencyGraph,
    target: &Pangenome,
    id_pool: &mut GlobalIDPool,
) -> Result<Pangenome, String> {
    // Work on a copy so the original target remains unchanged.
    let mut pangenome = target.clone();

    // Calculate and sort residual edges using the initial target.
    let sorted_residuals = build_sorted_residuals(source, target);

    for (edge, mut remaining) in sorted_residuals {
        // Determine which genomes can accommodate this edge.
        let mut slack = find_slack(&pangenome, edge);

        while remaining > 0 {
            if let Some(index) = slack.pop() {
                // Add the edge to an existing genome.
                let mut candidate = pangenome.genomes()[index].clone();

                if !candidate.add_edge(edge.0, edge.1) {
                    println!("Genome {} with \n\tHEADS:{:?}, \n\tTAILS{:?}",
                             candidate.genome_id,
                             candidate.heads, candidate.tails);
                    return Err(format!(
                        "Genome {} was selected as compatible but rejected edge {:?} \n {:?}",
                        candidate.genome_id, edge, candidate.print_paths()
                    ));
                }

                let genome_id = candidate.genome_id.clone();

                pangenome.replace_genome(&genome_id, candidate)?;
            } else {
                // No existing genome can accommodate the edge.
                let new_genome = new_genome_with_edge(edge, id_pool)?;
                pangenome.add_genome(new_genome);
            }

            remaining -= 1;
        }
    }

    Ok(pangenome)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_build_residuals_preserves_negative_values() {
        let mut genome = Genome::new("1");
        genome.add_path_sequence(&[1, 2]);

        let pangenome = Pangenome::new("P", vec![genome]);

        let mut source = WeightedAdjacencyGraph::default();
        source.insert((1, 2), 1);
        source.insert((2, 3), 2);
        source.insert((3, 3), 10);

        let residuals = build_residuals(&source, &pangenome);

        assert_eq!(residuals.get(&(1, 2)), Some(&0));
        assert_eq!(residuals.get(&(2, 3)), Some(&2));
        assert!(!residuals.contains_key(&(3, 3)));
    }
}