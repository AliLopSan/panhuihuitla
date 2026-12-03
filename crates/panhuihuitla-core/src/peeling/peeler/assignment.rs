use rustc_hash::{FxHashMap, FxHashSet};

use crate::datastructures::{
    Genome,
    Pangenome,
    WeightedAdjacencyGraph,
};
use crate::peeling::{
    Mst,
    MstAssignment,
};

use crate::tools::GlobalIDPool;

pub type WeightedAdjacencyList = FxHashMap<u32, Vec<(u32, usize)>>;

#[derive(Debug)]
pub struct PeelingResult {
    pub genomes: Vec<Genome>,
    pub residuals: WeightedAdjacencyGraph,
}

// Temp adj list specially built for this project.
pub fn build_adjacency_list(
    graph: &WeightedAdjacencyGraph,
) -> WeightedAdjacencyList {
    let mut adjacency_list = WeightedAdjacencyList::default();

    for (&(u, v), &weight) in graph {
        adjacency_list
            .entry(u)
            .or_default()
            .push((v, weight as usize));

        adjacency_list
            .entry(v)
            .or_default()
            .push((u, weight as usize));
    }

    // Keeping this for deterministic reasons
    for neighbors in adjacency_list.values_mut() {
        neighbors.sort_unstable_by_key(|&(gene, _)| gene);
    }

    adjacency_list
}

fn extract_components(
    adjacency_list: &WeightedAdjacencyList,
) -> Vec<FxHashSet<u32>> {
    let mut visited = FxHashSet::default();
    let mut components = Vec::new();

    for &start in adjacency_list.keys() {
        if visited.contains(&start) {
            continue;
        }

        let mut component = FxHashSet::default();
        let mut stack = vec![start];

        visited.insert(start);

        while let Some(node) = stack.pop() {
            component.insert(node);

            if let Some(neighbors) = adjacency_list.get(&node) {
                for &(neighbor, _) in neighbors {
                    if visited.insert(neighbor) {
                        stack.push(neighbor);
                    }
                }
            }
        }

        components.push(component);
    }

    components
}

fn peel_mst(
    mst: &Mst,
    residuals: &mut WeightedAdjacencyGraph,
) -> Vec<Vec<u32>> {
    // Each MST node stores the paths produced by its subtree.
    let mut paths_by_node: Vec<Vec<Vec<u32>>> =
        vec![Vec::new(); mst.len()];

    // Process children before parents.
    for node_idx in mst.postorder() {
        let node = &mst.nodes[node_idx];
        let gene = node.gene_id;

        // A leaf starts with a path containing only itself.
        if node.children.is_empty() {
            paths_by_node[node_idx].push(vec![gene]);
            continue;
        }

        // Process paths coming from each child.
        for &child_idx in &node.children {
            let child_gene = mst.nodes[child_idx].gene_id;

            let edge = if gene < child_gene {
                (gene, child_gene)
            } else {
                (child_gene, gene)
            };

            // Take ownership of the child's paths.
            let child_paths =
                std::mem::take(&mut paths_by_node[child_idx]);

            for mut path in child_paths {
                debug_assert_eq!(
                    path.last(),
                    Some(&child_gene),
                    "A path should end at the child gene"
                );

                // Extend the path if this edge still has
                // positive residual multiplicity.
                if let Some(count) = residuals.get_mut(&edge) {
                    if *count > 0 {
                        path.push(gene);
                        *count -= 1;
                    }
                }

                paths_by_node[node_idx].push(path);
            }
        }
    }

    // The root contains all paths extracted from this MST.
    std::mem::take(&mut paths_by_node[mst.root])
}

fn try_add_path_to_genome(
    genome: &mut Genome,
    path: &[u32],
) -> bool {
    if path.is_empty() {
        return false;
    }

    // Find genes shared by the path and the genome.
    let shared_genes: Vec<u32> = path
        .iter()
        .copied()
        .filter(|gene| genome.gene_set.contains(gene))
        .collect();

    match shared_genes.len() {
        // No shared genes: add the path as a separate path.
        0 => {
            if path.len() == 1 {
                genome.add_single_gene_path(path[0])
            } else {
                genome.add_path_sequence(path)
            }
        }

        // Exactly one shared gene: attempt to connect the path
        // to the existing genome through that gene.
        1 => {
            let shared_gene = shared_genes[0];

            let Some(&node_id) = genome.gene_to_id.get(&shared_gene) else {
                return false;
            };

            if genome.degree(node_id) >= 2 {
                return false;
            }

            // Work on a copy so a failed insertion cannot leave
            // the original genome partially modified.
            let mut candidate = genome.clone();

            for pair in path.windows(2) {
                if !candidate.add_edge(pair[0], pair[1]) {
                    return false;
                }
            }

            // The candidate is valid: commit the modification.
            *genome = candidate;
            true
        }

        // More than one shared gene: incompatible.
        _ => false,
    }
}

fn assign_paths_to_genomes(
    paths: Vec<Vec<u32>>,
    genomes: &mut Vec<Genome>,
    id_pool: &mut GlobalIDPool,
) -> Result<(), String> {
    for path in paths {
        if path.is_empty() {
            return Err("Cannot assign an empty path".to_string());
        }

        let mut assigned = false;

        // Try existing genomes in their current order.
        for genome in genomes.iter_mut() {
            if try_add_path_to_genome(genome, &path) {
                assigned = true;
                break;
            }
        }

        // If no existing genome can accommodate the path,
        // create a new genome.
        if !assigned {
            let genome_id = id_pool.get_next_id().to_string();
            let mut genome = Genome::new(genome_id);

            let success = if path.len() == 1 {
                genome.add_single_gene_path(path[0])
            } else {
                genome.add_path_sequence(&path)
            };

            if !success {
                return Err(format!(
                    "Could not create a genome from path {:?}",
                    path
                ));
            }

            genomes.push(genome);
        }
    }

    Ok(())
}

fn compute_component_genomes(
    mst: &Mst,
    component_graph: &WeightedAdjacencyGraph,
    id_pool: &mut GlobalIDPool,
) -> Result<PeelingResult, String> {
    // Each component gets its own mutable copy of the original graph.
    let mut residuals = component_graph.clone();

    // Extract paths from the MST, consuming residual edge multiplicities.
    let paths = peel_mst(mst, &mut residuals);

    // Assign paths to genomes.
    let mut genomes = Vec::new();

    assign_paths_to_genomes(
        paths,
        &mut genomes,
        id_pool,
    )?;

    Ok(PeelingResult {
        genomes,
        residuals,
    })
}

#[derive(Debug)]
pub struct AssignmentResult {
    pub pangenome: Pangenome,
    pub residuals: WeightedAdjacencyGraph,
}

fn extract_component_graph(
    graph: &WeightedAdjacencyGraph,
    component: &FxHashSet<u32>,
) -> WeightedAdjacencyGraph {
    graph
        .iter()
        .filter_map(|(&(u, v), &weight)| {
            if component.contains(&u) && component.contains(&v) {
                Some(((u, v), weight))
            } else {
                None
            }
        })
        .collect()
}

fn extract_component_adjacency_list(
    adjacency_list: &WeightedAdjacencyList,
    component: &FxHashSet<u32>,
) -> WeightedAdjacencyList {
    let mut result = WeightedAdjacencyList::default();

    for &gene in component {
        if let Some(neighbors) = adjacency_list.get(&gene) {
            let mut component_neighbors: Vec<_> = neighbors
                .iter()
                .copied()
                .filter(|(neighbor, _)| component.contains(neighbor))
                .collect();

            component_neighbors.sort_unstable_by_key(|&(neighbor, _)| neighbor);

            result.insert(gene, component_neighbors);
        }
    }

    result
}

fn merge_genomes(
    target: &mut Genome,
    source: &Genome,
) -> Result<(), String> {
    // Components should contain disjoint gene sets.
    if !target.gene_set.is_disjoint(&source.gene_set) {
        return Err(format!(
            "Cannot merge genome {} into {}: gene sets overlap",
            source.genome_id,
            target.genome_id
        ));
    }

    // Sort heads to make path insertion deterministic.
    let mut heads: Vec<u32> = source.heads.iter().copied().collect();
    heads.sort_unstable();

    for head_gene in heads {
        let node_id = *source
            .gene_to_id
            .get(&head_gene)
            .ok_or_else(|| {
                format!(
                    "Missing node ID for gene {} in genome {}",
                    head_gene,
                    source.genome_id
                )
            })?;

        let path = source.get_path_from_node(node_id);
        let sequence = path.get_sequence(&source.nodes);

        let success = if sequence.len() == 1 {
            target.add_single_gene_path(sequence[0])
        } else {
            target.add_path_sequence(&sequence)
        };

        if !success {
            return Err(format!(
                "Failed to merge path {:?} from genome {} into genome {}",
                sequence,
                source.genome_id,
                target.genome_id
            ));
        }
    }

    Ok(())
}

fn merge_component_genomes(
    component_genomes: Vec<Vec<Genome>>,
) -> Result<Vec<Genome>, String> {
    if component_genomes.is_empty() {
        return Ok(Vec::new());
    }

    // Find the component with the largest number of genomes.
    // In case of ties, retain the first component.
    let base_idx = component_genomes
        .iter()
        .enumerate()
        .max_by_key(|(idx, genomes)| (genomes.len(), std::cmp::Reverse(*idx)))
        .map(|(idx, _)| idx)
        .unwrap();

    let mut components = component_genomes;
    let mut final_genomes = components.swap_remove(base_idx);

    // Merge genome i from every other component into genome i
    // of the base component.
    for component in components {
        if component.len() > final_genomes.len() {
            return Err(
                "Component has more genomes than the selected base component"
                    .to_string()
            );
        }

        for (idx, source) in component.iter().enumerate() {
            merge_genomes(&mut final_genomes[idx], source)?;
        }
    }

    Ok(final_genomes)
}

pub fn assign_genomes(
    graph: &WeightedAdjacencyGraph,
    pangenome_id: impl Into<String>,
    id_pool: &mut GlobalIDPool,
) -> Result<AssignmentResult, String> {
    if graph.is_empty() {
        return Err("Cannot assign genomes from an empty graph".to_string());
    }

    // 1. Build adjacency list.
    let adjacency_list = build_adjacency_list(graph);

    // 2. Extract connected components.
    let mut components = extract_components(&adjacency_list);

    // Make component processing deterministic.
    for component in &mut components {
        // Nothing to do here: component is a set.
    }

    components.sort_unstable_by_key(|component| {
        component.iter().copied().min().unwrap_or(u32::MAX)
    });

    let mut component_genomes = Vec::with_capacity(components.len());

    let mut global_residuals = WeightedAdjacencyGraph::default();

    // 3. Process each connected component.
    for component in &components {
        let component_adjacency =
            extract_component_adjacency_list(&adjacency_list, component);

        let component_graph =
            extract_component_graph(graph, component);

        // Choose a deterministic starting gene.
        let start_gene = component
            .iter()
            .copied()
            .min()
            .ok_or_else(|| "Encountered an empty component".to_string())?;

        // Build maximum spanning tree.
        let mst = MstAssignment::build_mst(
            &component_adjacency,
            Some(start_gene),
        )?;

        // Peel the MST and assign its paths.
        let result = compute_component_genomes(
            &mst,
            &component_graph,
            id_pool,
        )?;

        // Collect component residuals.
        global_residuals.extend(result.residuals);

        component_genomes.push(result.genomes);
    }

    // 4. Merge component genomes.
    let genomes = merge_component_genomes(component_genomes)?;

    if genomes.is_empty() {
        return Err("Assignment produced no genomes".to_string());
    }

    // 5. Construct final pangenome.
    let pangenome = Pangenome::new(pangenome_id, genomes);

    Ok(AssignmentResult {
        pangenome,
        residuals: global_residuals,
    })
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::peeling::mst::tree::Mst;

    fn add_child(
        mst: &mut Mst,
        parent: usize,
        gene_id: u32,
        weight: usize,
    ) -> usize {
        mst.add_child(parent, gene_id, weight)
    }

    #[test]
    fn peels_a_single_node() {
        let mut mst = Mst::new(10);
        let mut residuals = WeightedAdjacencyGraph::default();

        let paths = peel_mst(&mst, &mut residuals);

        assert_eq!(paths, vec![vec![10]]);
    }

    #[test]
    fn peels_a_linear_tree() {
        let mut mst = Mst::new(1);

        let b = add_child(&mut mst, 0, 2, 1);
        add_child(&mut mst, b, 3, 1);

        let mut residuals = WeightedAdjacencyGraph::default();
        residuals.insert((1, 2), 1);
        residuals.insert((2, 3), 1);

        let paths = peel_mst(&mst, &mut residuals);

        assert_eq!(paths, vec![vec![3, 2, 1]]);
        assert_eq!(residuals[&(1, 2)], 0);
        assert_eq!(residuals[&(2, 3)], 0);
    }

    #[test]
    fn does_not_extend_when_residual_is_zero() {
        let mut mst = Mst::new(1);

        add_child(&mut mst, 0, 2, 1);

        let mut residuals = WeightedAdjacencyGraph::default();
        residuals.insert((1, 2), 0);

        let paths = peel_mst(&mst, &mut residuals);

        assert_eq!(paths, vec![vec![2]]);
    }

    #[test]
    fn handles_multiple_children() {
        let mut mst = Mst::new(1);

        let b = add_child(&mut mst, 0, 2, 1);
        let c = add_child(&mut mst, 0, 3, 1);

        add_child(&mut mst, b, 4, 1);
        add_child(&mut mst, c, 5, 1);

        let mut residuals = WeightedAdjacencyGraph::default();
        residuals.insert((1, 2), 1);
        residuals.insert((1, 3), 0);
        residuals.insert((2, 4), 1);
        residuals.insert((3, 5), 1);

        let paths = peel_mst(&mst, &mut residuals);

        assert_eq!(
            paths,
            vec![
                vec![4, 2, 1],
                vec![5, 3],
            ]
        );
    }

    fn make_genome(id: &str, genes: &[u32]) -> Genome {
        let mut genome = Genome::new(id);

        assert!(genome.add_path_sequence(genes));

        genome
    }

    #[test]
    fn adds_disjoint_path_to_existing_genome() {
        let mut genome = make_genome("1", &[1, 2]);
        let path = vec![3, 4];

        assert!(try_add_path_to_genome(&mut genome, &path));

        assert_eq!(genome.gene_set.len(), 4);
        assert!(genome.has_edge(1, 2));
        assert!(genome.has_edge(3, 4));
        assert!(genome.check_integrity().is_ok());
    }

    #[test]
    fn connects_path_at_one_shared_gene() {
        let mut genome = make_genome("1", &[1, 2]);
        let path = vec![2, 3, 4];

        assert!(try_add_path_to_genome(&mut genome, &path));

        assert!(genome.has_edge(1, 2));
        assert!(genome.has_edge(2, 3));
        assert!(genome.has_edge(3, 4));
        assert_eq!(genome.gene_set.len(), 4);
        assert!(genome.check_integrity().is_ok());
    }

    #[test]
    fn rejects_path_with_multiple_shared_genes() {
        let mut genome = make_genome("1", &[1, 2, 3]);
        let path = vec![1, 4, 3];

        let original = genome.clone();

        assert!(!try_add_path_to_genome(&mut genome, &path));
        assert_eq!(genome.gene_set, original.gene_set);
        assert_eq!(
            genome.edges().collect::<Vec<_>>(),
            original.edges().collect::<Vec<_>>()
        );
    }

    #[test]
    fn rejects_connection_when_shared_gene_is_full() {
        let mut genome = make_genome("1", &[1, 2, 3]);
        let path = vec![2, 4];

        assert!(!try_add_path_to_genome(&mut genome, &path));
        assert!(!genome.gene_set.contains(&4));
    }

    #[test]
    fn creates_new_genome_when_no_existing_genome_is_compatible() {
        let mut genomes = vec![
            make_genome("1", &[1, 2, 3]),
        ];

        let mut pool = GlobalIDPool::new(2);

        let result = assign_paths_to_genomes(
            vec![vec![1, 4, 3]],
            &mut genomes,
            &mut pool,
        );

        assert!(result.is_ok());
        assert_eq!(genomes.len(), 2);
        assert_eq!(genomes[1].genome_id, "2");
        assert!(genomes[1].gene_set.contains(&1));
        assert!(genomes[1].gene_set.contains(&3));
        assert!(genomes[1].gene_set.contains(&4));
    }

    #[test]
    fn computes_genomes_for_simple_component() {
        let mut mst = Mst::new(1);
        let child = mst.add_child(mst.root, 2, 2);
        mst.add_child(child, 3, 1);

        let mut component_graph = WeightedAdjacencyGraph::default();
        component_graph.insert((1, 2), 2);
        component_graph.insert((2, 3), 1);

        let mut pool = GlobalIDPool::new(1);

        let result = compute_component_genomes(
            &mst,
            &component_graph,
            &mut pool,
        )
            .unwrap();

        assert_eq!(result.genomes.len(), 1);

        let genome = &result.genomes[0];

        assert_eq!(genome.gene_set.len(), 3);
        assert!(genome.has_edge(1, 2));
        assert!(genome.has_edge(2, 3));
        assert!(genome.check_integrity().is_ok());

        assert_eq!(result.residuals[&(1, 2)], 1);
        assert_eq!(result.residuals[&(2, 3)], 0);

        // The original graph must remain unchanged.
        assert_eq!(component_graph[&(1, 2)], 2);
        assert_eq!(component_graph[&(2, 3)], 1);
    }

    #[test]
    fn computes_genomes_for_branching_component() {
        let mut mst = Mst::new(1);

        let left = mst.add_child(mst.root, 2, 1);
        let right = mst.add_child(mst.root, 3, 1);

        mst.add_child(left, 4, 1);
        mst.add_child(right, 5, 1);

        let mut component_graph = WeightedAdjacencyGraph::default();

        component_graph.insert((1, 2), 1);
        component_graph.insert((1, 3), 1);
        component_graph.insert((2, 4), 1);
        component_graph.insert((3, 5), 1);

        let mut pool = GlobalIDPool::new(1);

        let result = compute_component_genomes(
            &mst,
            &component_graph,
            &mut pool,
        )
            .unwrap();

        assert_eq!(result.genomes.len(), 1);

        for genome in &result.genomes {
            assert!(genome.check_integrity().is_ok());
        }

        assert_eq!(result.residuals[&(1, 2)], 0);
        assert_eq!(result.residuals[&(1, 3)], 0);
        assert_eq!(result.residuals[&(2, 4)], 0);
        assert_eq!(result.residuals[&(3, 5)], 0);

        assert_eq!(result.genomes.len(), 1);

        let genome = &result.genomes[0];

        assert_eq!(genome.gene_set.len(), 5);

        assert!(genome.has_edge(4, 2));
        assert!(genome.has_edge(2, 1));
        assert!(genome.has_edge(5, 3));

        assert!(genome.check_integrity().is_ok());
    }

    #[test]
    fn assigns_genomes_for_single_component() {
        let mut graph = WeightedAdjacencyGraph::default();
        graph.insert((1, 2), 1);
        graph.insert((2, 3), 1);

        let mut pool = GlobalIDPool::new(1);

        let result = assign_genomes(
            &graph,
            "P1",
            &mut pool,
        ).unwrap();

        assert_eq!(result.pangenome.len(), 1);
        assert_eq!(result.pangenome.total_gene_count(), 3);

        assert!(result.pangenome.genomes()[0].check_integrity().is_ok());
    }

    #[test]
    fn rejects_empty_graph() {
        let graph = WeightedAdjacencyGraph::default();
        let mut pool = GlobalIDPool::new(1);

        let result = assign_genomes(
            &graph,
            "P1",
            &mut pool,
        );

        assert!(result.is_err());
    }
}