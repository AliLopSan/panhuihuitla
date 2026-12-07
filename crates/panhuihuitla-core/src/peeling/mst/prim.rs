
use std::collections::BinaryHeap;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::peeling::mst::tree::Mst;

pub struct MstAssignment;

impl MstAssignment {
    pub fn build_mst(
        adj_list: &FxHashMap<u32, Vec<(u32, usize)>>,
        start_node: Option<u32>,
    ) -> Result<Mst, String> {

        if adj_list.is_empty() {
            return Err("Cannot build MST from an empty adjacency list".into());
        }

        let start = match start_node {
            Some(node) if adj_list.contains_key(&node) => node,
            Some(node) => {
                return Err(format!("Starting node {node} does not exist"));
            }
            None => *adj_list.keys().min().unwrap(),
        };

        let mut mst = Mst::new(start);

        let mut visited: FxHashSet<u32> = FxHashSet::default();

        let mut node_cache: FxHashMap<u32, usize> =
            FxHashMap::default();

        let mut pq: BinaryHeap<(usize, u32, u32)> =
            BinaryHeap::new();

        visited.insert(start);
        node_cache.insert(start, mst.root);

        Self::add_edges(
            &mut pq,
            start,
            adj_list,
            &visited,
        );

        while let Some((weight, u, v)) = pq.pop() {

            if visited.contains(&v) {
                continue;
            }

            let parent_idx = *node_cache
                .get(&u)
                .ok_or_else(|| format!("Parent {u} not found"))?;

            let child_idx = mst.add_child(
                parent_idx,
                v,
                weight,
            );

            visited.insert(v);
            node_cache.insert(v, child_idx);

            Self::add_edges(
                &mut pq,
                v,
                adj_list,
                &visited,
            );
        }

        if visited.len() != adj_list.len() {
            return Err(format!(
                "Graph is disconnected: visited {} of {} vertices",
                visited.len(),
                adj_list.len(),
            ));
        }

        Ok(mst)
    }

    fn add_edges(
        pq: &mut BinaryHeap<(usize, u32, u32)>,
        node: u32,
        adj_list: &FxHashMap<u32, Vec<(u32, usize)>>,
        visited: &FxHashSet<u32>,
    ) {
        if let Some(neighbors) = adj_list.get(&node) {
            for &(neighbor, weight) in neighbors {
                if !visited.contains(&neighbor) {
                    pq.push((weight, node, neighbor));
                }
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use rustc_hash::FxHashMap;

    fn add_undirected_edge(
        graph: &mut FxHashMap<u32, Vec<(u32, usize)>>,
        u: u32,
        v: u32,
        weight: usize,
    ) {
        graph.entry(u).or_default().push((v, weight));
        graph.entry(v).or_default().push((u, weight));
    }

    #[test]
    fn test_prim_maximum_spanning_tree() {
        let mut graph = FxHashMap::default();

        for node in 1..=4 {
            graph.insert(node, Vec::new());
        }

        add_undirected_edge(&mut graph, 1, 2, 10);
        add_undirected_edge(&mut graph, 1, 3, 8);
        add_undirected_edge(&mut graph, 2, 3, 7);
        add_undirected_edge(&mut graph, 2, 4, 6);
        add_undirected_edge(&mut graph, 3, 4, 9);
        add_undirected_edge(&mut graph, 1, 4, 1);

        let mst = MstAssignment::build_mst(&graph, Some(1)).unwrap();

        assert_eq!(mst.len(), 4);

        let total_weight: usize = mst.nodes
            .iter()
            .filter_map(|node| node.parent_edge_weight)
            .sum();

        assert_eq!(total_weight, 27);
    }
}