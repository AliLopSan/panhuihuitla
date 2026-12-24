use crate::model::WeightedAdjacencyGraph;
use crate::tree::Tree;
use rustc_hash::FxHashMap;

pub trait AncestralReconstructionRule {
    /// Computes the ancestral graph given the graphs of its children.
    fn reconstruct(&self, child_graphs: &[&WeightedAdjacencyGraph]) -> WeightedAdjacencyGraph;
}

/// The current rule: Adjacency (u, v) must appear in at least 2 children,
/// and its weight is the maximum weight across those children.
pub struct MajorityMaxWeightRule;

impl AncestralReconstructionRule for MajorityMaxWeightRule {
    fn reconstruct(&self, child_graphs: &[&WeightedAdjacencyGraph]) -> WeightedAdjacencyGraph {
        let mut parent_graph = WeightedAdjacencyGraph::default();

        if child_graphs.is_empty() {
            return parent_graph;
        }

        // Track edge frequencies (how many children contain (u, v)) and max weights
        // Since adjacencies are already standardized as (u, v) with u < v,
        // keys are direct and lookups are O(1) via FxHashMap.
        let mut edge_counts: FxHashMap<(u32, u32), usize> = FxHashMap::default();
        let mut edge_max_weights: FxHashMap<(u32, u32), u32> = FxHashMap::default();

        for graph in child_graphs {
            for (&edge, &weight) in *graph {
                *edge_counts.entry(edge).or_insert(0) += 1;
                let max_w = edge_max_weights.entry(edge).or_insert(weight);
                if weight > *max_w {
                    *max_w = weight;
                }
            }
        }

        // Apply criteria: present in at least 2 children
        for (edge, count) in edge_counts {
            if count >= 2 {
                if let Some(&max_w) = edge_max_weights.get(&edge) {
                    parent_graph.insert(edge, max_w);
                }
            }
        }

        parent_graph
    }
}

/// Non-weighted (unitary) rule: Adjacency (u, v) must appear in at least 2 children,
/// and is assigned a constant weight of 1 in the ancestral graph.
pub struct MajorityUnitaryRule;

impl AncestralReconstructionRule for MajorityUnitaryRule {
    fn reconstruct(&self, child_graphs: &[&WeightedAdjacencyGraph]) -> WeightedAdjacencyGraph {
        let mut parent_graph = WeightedAdjacencyGraph::default();

        if child_graphs.is_empty() {
            return parent_graph;
        }

        let mut edge_counts: FxHashMap<(u32, u32), usize> = FxHashMap::default();

        for graph in child_graphs {
            for &edge in graph.keys() {
                *edge_counts.entry(edge).or_insert(0) += 1;
            }
        }

        for (edge, count) in edge_counts {
            if count >= 2 {
                parent_graph.insert(edge, 1);
            }
        }

        parent_graph
    }
}

pub fn run_ancestral_reconstruction(tree: &Tree, rule: &impl AncestralReconstructionRule) {
    // postorder() guarantees children are processed before their parents
    for node_rc in tree.postorder() {
        let mut borrow = node_rc.borrow_mut();

        if borrow.is_leaf() {
            continue;
        }

        let child_graphs: Vec<WeightedAdjacencyGraph> = borrow
            .children
            .iter()
            .map(|child| child.borrow().graph.clone())
            .collect();

        let child_refs: Vec<&WeightedAdjacencyGraph> = child_graphs.iter().collect();

        borrow.graph = rule.reconstruct(&child_refs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_majority_max_weight_rule() {
        let rule = MajorityMaxWeightRule;

        // Child 1 has edges: (1, 2) weight 5, (2, 3) weight 2
        let mut g1 = WeightedAdjacencyGraph::default();
        g1.insert((1, 2), 5);
        g1.insert((2, 3), 2);

        // Child 2 has edges: (1, 2) weight 8, (3, 4) weight 4
        let mut g2 = WeightedAdjacencyGraph::default();
        g2.insert((1, 2), 8);
        g2.insert((3, 4), 4);

        // Child 3 has edges: (2, 3) weight 1, (3, 4) weight 3
        let mut g3 = WeightedAdjacencyGraph::default();
        g3.insert((2, 3), 1);
        g3.insert((3, 4), 3);

        let child_graphs = vec![&g1, &g2, &g3];
        let parent_graph = rule.reconstruct(&child_graphs);

        // Edge (1, 2) appears in g1 and g2 (count = 2 >= 2). Max weight = max(5, 8) = 8.
        assert_eq!(parent_graph.get(&(1, 2)), Some(&8));

        // Edge (2, 3) appears in g1 and g3 (count = 2 >= 2). Max weight = max(2, 1) = 2.
        assert_eq!(parent_graph.get(&(2, 3)), Some(&2));

        // Edge (3, 4) appears in g2 and g3 (count = 2 >= 2). Max weight = max(4, 3) = 4.
        assert_eq!(parent_graph.get(&(3, 4)), Some(&4));

        // Total expected edges in parent graph = 3
        assert_eq!(parent_graph.len(), 3);
    }

    #[test]
    fn test_ancestral_reconstruction_threshold_filtering() {
        let rule = MajorityMaxWeightRule;

        // Edge (10, 20) appears in only 1 child (count = 1 < 2) -> should be excluded
        let mut g1 = WeightedAdjacencyGraph::default();
        g1.insert((10, 20), 100);

        let mut g2 = WeightedAdjacencyGraph::default();
        g2.insert((10, 20), 50); // wait, if it's in g1 and g2, count = 2. Let's put it in only g1.

        let mut g1 = WeightedAdjacencyGraph::default();
        g1.insert((10, 20), 100);
        let g2 = WeightedAdjacencyGraph::default();

        let child_graphs = vec![&g1, &g2];
        let parent_graph = rule.reconstruct(&child_graphs);

        // Should be empty because count < 2
        assert!(parent_graph.is_empty());
    }

    fn sample_children() -> (
        WeightedAdjacencyGraph,
        WeightedAdjacencyGraph,
        WeightedAdjacencyGraph,
    ) {
        // Child 1: (1, 2) w=5, (2, 3) w=2
        let mut g1 = WeightedAdjacencyGraph::default();
        g1.insert((1, 2), 5);
        g1.insert((2, 3), 2);

        // Child 2: (1, 2) w=8, (3, 4) w=4, (9, 10) w=7 (only in g2)
        let mut g2 = WeightedAdjacencyGraph::default();
        g2.insert((1, 2), 8);
        g2.insert((3, 4), 4);
        g2.insert((9, 10), 7);

        // Child 3: (2, 3) w=1, (3, 4) w=3
        let mut g3 = WeightedAdjacencyGraph::default();
        g3.insert((2, 3), 1);
        g3.insert((3, 4), 3);

        (g1, g2, g3)
    }

    #[test]
    fn test_ancestor_weight_rule() {
        let (g1, g2, g3) = sample_children();
        let child_graphs = vec![&g1, &g2, &g3];

        let ancestor_weight = MajorityMaxWeightRule.reconstruct(&child_graphs);

        assert_eq!(ancestor_weight.get(&(1, 2)), Some(&8));
        assert_eq!(ancestor_weight.get(&(2, 3)), Some(&2));
        assert_eq!(ancestor_weight.get(&(3, 4)), Some(&4));
        assert_eq!(ancestor_weight.get(&(9, 10)), None);
        assert_eq!(ancestor_weight.len(), 3);
    }

    #[test]
    fn test_ancestor_unitary_rule() {
        let (g1, g2, g3) = sample_children();
        let child_graphs = vec![&g1, &g2, &g3];

        let ancestor_unitary = MajorityUnitaryRule.reconstruct(&child_graphs);

        // Edges appearing in >= 2 children get weight 1
        assert_eq!(ancestor_unitary.get(&(1, 2)), Some(&1));
        assert_eq!(ancestor_unitary.get(&(2, 3)), Some(&1));
        assert_eq!(ancestor_unitary.get(&(3, 4)), Some(&1));

        // Edge appearing in only 1 child is excluded
        assert_eq!(ancestor_unitary.get(&(9, 10)), None);
        assert_eq!(ancestor_unitary.len(), 3);
    }
}
