use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct ComponentTopology {
    pub nodes: FxHashSet<u32>,
    pub sub_adj_list: FxHashMap<u32, Vec<(u32, usize)>>,
    pub sub_adj_matrix: FxHashMap<(u32, u32), usize>,
}

pub struct TopologicalExplorer {
    pub adj_list: FxHashMap<u32, Vec<(u32, usize)>>,
    pub directed: bool,
    pub degrees: FxHashMap<u32, usize>,
}
impl TopologicalExplorer {
    ///Initialize explorer with a pre-constructed adjacency list.

    pub fn new(adj_list: FxHashMap<u32, Vec<(u32, usize)>>, directed: bool) -> Self {
        let mut degrees = FxHashMap::default();
        if directed {
            for (&source, neighbors) in &adj_list {
                *degrees.entry(source).or_insert(0) += neighbors.len();
            }
        } else {
            for (&node, neighbors) in &adj_list {
                (degrees).insert(node, neighbors.len());
            }
        }
        Self {
            adj_list,
            directed,
            degrees,
        }
    }
    ///  Segments the graph into ccs using BFS.

    pub fn extract_components(&self) -> Vec<ComponentTopology> {
        let mut visited: FxHashSet<u32> = FxHashSet::default();
        let mut components: Vec<ComponentTopology> = Vec::new();

        let mut all_nodes: Vec<u32> = self.adj_list.keys().cloned().collect();
        all_nodes.sort_unstable();

        for root_node in all_nodes {
            if visited.contains(&root_node) {
                continue;
            }
            let mut component_nodes: FxHashSet<u32> = FxHashSet::default();
            let mut sub_adj_list: FxHashMap<u32, Vec<(u32, usize)>> = FxHashMap::default();
            let mut sub_adj_matrix: FxHashMap<(u32, u32), usize> = FxHashMap::default();
            let mut queue: VecDeque<u32> = VecDeque::new();

            visited.insert(root_node);
            queue.push_back(root_node);

            while let Some(current) = queue.pop_front() {
                component_nodes.insert(current);

                let neighbors = self.adj_list.get(&current).cloned().unwrap_or_default();

                sub_adj_list.insert(current, neighbors.clone());

                for &(neighbor, weight) in &neighbors {
                    let edge_key = if !self.directed {
                        if current < neighbor {
                            (current, neighbor)
                        } else {
                            (neighbor, current)
                        }
                    } else {
                        (current, neighbor)
                    };

                    if visited.insert(neighbor) {
                        queue.push_back(neighbor);
                    }
                }
            }
            components.push(ComponentTopology {
                nodes: component_nodes,
                sub_adj_list,
                sub_adj_matrix,
            });
        }
        components
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_undirected_sample() -> FxHashMap<u32, Vec<(u32, usize)>> {
        let mut adj: FxHashMap<u32, Vec<(u32, usize)>> = FxHashMap::default();

        // Component 1: 1 --(5)-- 2 --(3)-- 3
        adj.insert(1, vec![(2, 5)]);
        adj.insert(2, vec![(1, 5), (3, 3)]);
        adj.insert(3, vec![(2, 3)]);

        // Component 2: 10 --(7)-- 20
        adj.insert(10, vec![(20, 7)]);
        adj.insert(20, vec![(10, 7)]);

        adj
    }

    #[test]
    fn test_empty_graph() {
        let empty_adj: FxHashMap<u32, Vec<(u32, usize)>> = FxHashMap::default();
        let explorer = TopologicalExplorer::new(empty_adj, false);

        let components = explorer.extract_components();

        assert_eq!(components.len(), 0);
        assert!(explorer.degrees.is_empty());
    }

    #[test]
    fn test_disconnected_components_undirected() {
        let adj = build_undirected_sample();
        let explorer = TopologicalExplorer::new(adj, false);

        assert_eq!(explorer.degrees.get(&2), Some(&2));
        assert_eq!(explorer.degrees.get(&1), Some(&1));

        let components = explorer.extract_components();
        assert_eq!(components.len(), 2);

        // First component starts at sorted smallest root node `1`
        let comp0 = &components[0];
        assert_eq!(comp0.nodes.len(), 3);
        for expected_node in [1_u32, 2_u32, 3_u32] {
            assert!(comp0.nodes.contains(&expected_node));
        }
        assert!(!comp0.nodes.contains(&10));

        // Second component starts at `10`
        let comp1 = &components[1];
        assert_eq!(comp1.nodes.len(), 2);
        assert!(comp1.nodes.contains(&10));
        assert!(comp1.nodes.contains(&20));
    }

    #[test]
    fn test_isolated_node() {
        let mut adj: FxHashMap<u32, Vec<(u32, usize)>> = FxHashMap::default();
        adj.insert(42, Vec::new());

        let explorer = TopologicalExplorer::new(adj, false);
        assert_eq!(explorer.degrees.get(&42), Some(&0));

        let components = explorer.extract_components();
        assert_eq!(components.len(), 1);
        assert_eq!(components[0].nodes.len(), 1);
        assert!(components[0].nodes.contains(&42));
        assert!(components[0].sub_adj_matrix.is_empty());
    }

    #[test]
    fn test_directed_degrees_and_components() {
        let mut adj: FxHashMap<u32, Vec<(u32, usize)>> = FxHashMap::default();
        adj.insert(1, vec![(2, 4), (3, 6)]);
        adj.insert(2, vec![(3, 2)]);
        adj.insert(3, Vec::new());

        let explorer = TopologicalExplorer::new(adj, true);
        assert_eq!(explorer.degrees.get(&1), Some(&2));
        assert_eq!(explorer.degrees.get(&2), Some(&1));
        assert_eq!(explorer.degrees.get(&3), Some(&0));

        let components = explorer.extract_components();
        assert_eq!(components.len(), 1);
        assert_eq!(components[0].nodes.len(), 3);
    }

    #[test]
    fn test_deterministic_component_order() {
        let adj = build_undirected_sample();
        let explorer = TopologicalExplorer::new(adj, false);

        let first_run = explorer.extract_components();
        let second_run = explorer.extract_components();

        assert_eq!(first_run.len(), second_run.len());
        for i in 0..first_run.len() {
            assert_eq!(first_run[i].nodes.len(), second_run[i].nodes.len());
            for &node in &first_run[i].nodes {
                assert!(second_run[i].nodes.contains(&node));
            }
        }
    }
}
