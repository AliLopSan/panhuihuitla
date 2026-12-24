/// Main Data Structures
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IntegrityError {
    #[error("gene {gene} has degree {degree}, which exceeds the maximum allowed degree of 2")]
    DegreeExceeded { gene: u32, degree: usize },

    #[error("cycle detected involving gene {gene}")]
    CycleDetected { gene: u32 },

    #[error("bookkeeping mismatch: {details}")]
    BookkeepingMismatch { details: String },
}
/// A weighted undirected adjacency graph: maps gene pairs (a, b) with a < b to their frequency.
pub type WeightedAdjacencyGraph = FxHashMap<(u32, u32), u32>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u32);

#[derive(Debug, Clone)]
pub struct GenomeNode {
    pub gene_value: u32,
    pub prev: Option<NodeId>,
    pub next: Option<NodeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Path {
    pub head: NodeId,
    pub tail: NodeId,
}

impl Path {
    pub fn new(head: NodeId, tail: NodeId) -> Self {
        Self { head, tail }
    }

    /// Computes the path length by traversing from head to tail using the node arena.
    pub fn len(&self, nodes: &[GenomeNode]) -> usize {
        let mut count = 0;
        let mut curr = Some(self.head);
        while let Some(node_id) = curr {
            count += 1;
            if node_id == self.tail {
                break;
            }
            curr = nodes[node_id.0 as usize].next;
        }
        count
    }
    /// Returns true if the given NodeId is part of this path.
    pub fn contains_node(&self, nodes: &[GenomeNode], target: NodeId) -> bool {
        let mut curr = Some(self.head);
        while let Some(node_id) = curr {
            if node_id == target {
                return true;
            }
            if node_id == self.tail {
                break;
            }
            curr = nodes[node_id.0 as usize].next;
        }
        false
    }
    /// Extracts the sequential gene values from head to tail.
    pub fn get_sequence(&self, nodes: &[GenomeNode]) -> Vec<u32> {
        let mut sequence = Vec::new();
        let mut curr = Some(self.head);
        while let Some(node_id) = curr {
            let node = &nodes[node_id.0 as usize];
            sequence.push(node.gene_value);
            if node_id == self.tail {
                break;
            }
            curr = node.next;
        }
        sequence
    }
    /// Appends a single node to the end (tail) of the path.
    /// Updates the path's tail handle and returns the updated Path.
    pub fn append(mut self, nodes: &mut [GenomeNode], new_node_id: NodeId) -> Path {
        nodes[self.tail.0 as usize].next = Some(new_node_id);
        nodes[new_node_id.0 as usize].prev = Some(self.tail);
        nodes[new_node_id.0 as usize].next = None;

        self.tail = new_node_id;
        self
    }

    /// Prepends a single node to the start (head) of the path.
    /// Updates the path's head handle and returns the updated Path.
    pub fn prepend(mut self, nodes: &mut [GenomeNode], new_node_id: NodeId) -> Path {
        nodes[new_node_id.0 as usize].next = Some(self.head);
        nodes[self.head.0 as usize].prev = Some(new_node_id);
        nodes[new_node_id.0 as usize].prev = None;

        self.head = new_node_id;
        self
    }

    /// Extends this path by appending another path to its tail.
    /// (Joins self's tail to other's head).
    pub fn extend(self, nodes: &mut [GenomeNode], other: Path) -> Path {
        nodes[self.tail.0 as usize].next = Some(other.head);
        nodes[other.head.0 as usize].prev = Some(self.tail);

        Path {
            head: self.head,
            tail: other.tail,
        }
    }

    /// Reverses the path in-place within the node arena by swapping prev/next pointers.
    /// Returns the new Path with swapped head and tail.
    pub fn reverse(self, nodes: &mut [GenomeNode]) -> Path {
        let mut curr = Some(self.head);
        while let Some(node_id) = curr {
            let node = &mut nodes[node_id.0 as usize];
            let next_node = node.next; // Cache original next before swapping
            std::mem::swap(&mut node.prev, &mut node.next);

            if node_id == self.tail {
                break;
            }
            curr = next_node;
        }

        // Old tail becomes the new head, old head becomes the new tail
        Path {
            head: self.tail,
            tail: self.head,
        }
    }
}

pub struct EdgeIter<'a> {
    nodes: &'a [GenomeNode],
    current_idx: usize,
}

impl<'a> Iterator for EdgeIter<'a> {
    type Item = (u32, u32);

    fn next(&mut self) -> Option<Self::Item> {
        while self.current_idx < self.nodes.len() {
            let node = &self.nodes[self.current_idx];
            let current_gene = node.gene_value;
            self.current_idx += 1;

            if let Some(next_id) = node.next {
                let next_node = &self.nodes[next_id.0 as usize];
                let next_gene = next_node.gene_value;

                // Standardize undirected edge: smallest gene value first
                let edge = if current_gene < next_gene {
                    (current_gene, next_gene)
                } else {
                    (next_gene, current_gene)
                };

                return Some(edge);
            }
        }
        None
    }
}

#[derive(Debug, Clone)]
pub struct Genome {
    pub genome_id: String,
    pub nodes: Vec<GenomeNode>, //All nodes are stored here
    pub gene_to_id: FxHashMap<u32, NodeId>,
    pub gene_set: FxHashSet<u32>,
    pub heads: FxHashSet<u32>,
    pub tails: FxHashSet<u32>,
}

impl Genome {
    /// Initialization function
    pub fn new(genome_id: impl Into<String>) -> Self {
        Self {
            genome_id: genome_id.into(),
            nodes: Vec::new(),
            gene_to_id: FxHashMap::default(),
            gene_set: FxHashSet::default(),
            heads: FxHashSet::default(),
            tails: FxHashSet::default(),
        }
    }
    /// Returns the total number of distinct genes currently in the genome.
    pub fn num_genes(&self) -> usize {
        self.nodes.len()
    }

    /// Returns `true` if the genome contains no genes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    /// Adds new nodes to the Genome struct
    pub fn add_node(&mut self, gene_value: u32) -> NodeId {
        let new_id = NodeId(self.nodes.len() as u32);
        let node = GenomeNode {
            gene_value,
            prev: None,
            next: None,
        };
        self.nodes.push(node);
        self.gene_to_id.insert(gene_value, new_id);
        self.gene_set.insert(gene_value);
        new_id
    }
    /// Returns an iterator over all directed edges in the genome path forest.
    pub fn edges(&self) -> EdgeIter<'_> {
        EdgeIter {
            nodes: &self.nodes,
            current_idx: 0,
        }
    }
    /// Transforms the genome path forest into an undirected adjacency list.
    ///
    /// Every gene present in `self.nodes` is initialized as a key.
    pub fn as_adjacency_list(&self) -> FxHashMap<u32, FxHashSet<u32>> {
        let mut adj: FxHashMap<u32, FxHashSet<u32>> =
            FxHashMap::with_capacity_and_hasher(self.nodes.len(), Default::default());

        // Pre-populate every node so isolated genes map to an empty set
        for node in &self.nodes {
            adj.entry(node.gene_value).or_default();
        }

        // Insert undirected edges
        for (u, v) in self.edges() {
            if let Some(neighbors) = adj.get_mut(&u) {
                neighbors.insert(v);
            }
            if let Some(neighbors) = adj.get_mut(&v) {
                neighbors.insert(u);
            }
        }

        adj
    }
    /// Calculates the degree of a given node
    pub fn degree(&self, node_id: NodeId) -> usize {
        let node = &self.nodes[node_id.0 as usize];
        let mut degree = 0;
        if node.prev.is_some() {
            degree += 1;
        }
        if node.next.is_some() {
            degree += 1;
        }
        degree
    }
    /// Checks whether an undirected edge (u,v) exists in the genome.
    pub fn has_edge(&self, u: u32, v: u32) -> bool {
        let u_id = match self.gene_to_id.get(&u) {
            Some(&id) => id,
            None => return false,
        };
        let v_id = match self.gene_to_id.get(&v) {
            Some(&id) => id,
            None => return false,
        };

        let u_node = &self.nodes[u_id.0 as usize];
        let v_node = &self.nodes[v_id.0 as usize];

        // An undirected edge exists if u points to v OR v points to u
        (u_node.next == Some(v_id) || u_node.prev == Some(v_id))
            || (v_node.next == Some(u_id) || v_node.prev == Some(u_id))
    }
    /// Adds a new edge, handles all possible path merge inconvinients
    pub fn add_edge(&mut self, u: u32, v: u32) -> bool {
        if u == v {
            return false;
        }
        if self.has_edge(u, v) {
            return false;
        }

        let u_exists = self.gene_set.contains(&u);
        let v_exists = self.gene_set.contains(&v);
        if u_exists {
            let u_id = self.gene_to_id[&u];
            if self.degree(u_id) >= 2 {
                return false;
            }
        }
        if v_exists {
            let v_id = self.gene_to_id[&v];
            if self.degree(v_id) >= 2 {
                return false;
            }
        }

        let u_id = if u_exists {
            self.gene_to_id[&u]
        } else {
            self.add_node(u)
        };
        let v_id = if v_exists {
            self.gene_to_id[&v]
        } else {
            self.add_node(v)
        };

        if !u_exists && !v_exists {
            self.handle_both_new(u_id, v_id)
        } else if !u_exists || !v_exists {
            self.handle_single_new(u_id, v_id, !u_exists)
        } else {
            self.handle_path_merge(u_id, v_id)
        }
    }
    fn is_single_edge_path(&self, path: &Path) -> bool {
        path.len(&self.nodes) == 2
    }

    /// Helper to get a Path handle from any node by walking its boundaries
    pub fn get_path_from_node(&self, node_id: NodeId) -> Path {
        let mut head = node_id;
        while let Some(prev) = self.nodes[head.0 as usize].prev {
            head = prev;
        }
        let mut tail = node_id;
        while let Some(next) = self.nodes[tail.0 as usize].next {
            tail = next;
        }
        Path::new(head, tail)
    }

    fn handle_both_new(&mut self, u_id: NodeId, v_id: NodeId) -> bool {
        self.nodes[u_id.0 as usize].next = Some(v_id);
        self.nodes[v_id.0 as usize].prev = Some(u_id);

        let u_val = self.nodes[u_id.0 as usize].gene_value;
        let v_val = self.nodes[v_id.0 as usize].gene_value;

        self.heads.insert(u_val);
        self.tails.insert(v_val);
        debug_assert!(
            self.check_integrity().is_ok(),
            "Genome invariant violated after add_edge (both new u = {}, v={})",
            u_val,
            v_val
        );
        true
    }

    fn handle_single_new(&mut self, u_id: NodeId, v_id: NodeId, u_is_new: bool) -> bool {
        let (new_id, existing_id) = if u_is_new { (u_id, v_id) } else { (v_id, u_id) };
        let path = self.get_path_from_node(existing_id);

        let head_val = self.nodes[path.head.0 as usize].gene_value;
        let tail_val = self.nodes[path.tail.0 as usize].gene_value;
        let new_val = self.nodes[new_id.0 as usize].gene_value;

        if existing_id == path.tail {
            self.tails.remove(&tail_val);
            self.tails.insert(new_val);
            path.append(&mut self.nodes, new_id);
            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge (single new = {})",
                new_val
            );
            return true;
        }

        if existing_id == path.head {
            self.heads.remove(&head_val);
            self.heads.insert(new_val);
            path.prepend(&mut self.nodes, new_id);
            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge (single new)"
            );
            return true;
        }
        false
    }
    fn handle_single_edge_merge(
        &mut self,
        u_id: NodeId,
        v_id: NodeId,
        u_path: Path,
        v_path: Path,
    ) -> bool {
        let u_is_head = u_id == u_path.head;
        let u_is_tail = u_id == u_path.tail;
        let v_is_head = v_id == v_path.head;
        let v_is_tail = v_id == v_path.tail;

        let u_head_val = self.nodes[u_path.head.0 as usize].gene_value;
        let u_tail_val = self.nodes[u_path.tail.0 as usize].gene_value;
        let v_head_val = self.nodes[v_path.head.0 as usize].gene_value;
        let v_tail_val = self.nodes[v_path.tail.0 as usize].gene_value;

        // u_tail -> v_head
        if u_is_tail && v_is_head {
            self.tails.remove(&u_tail_val);
            self.heads.remove(&v_head_val);
            u_path.extend(&mut self.nodes, v_path);
            return true;
        }

        // v_tail -> u_head
        if v_is_tail && u_is_head {
            self.tails.remove(&v_tail_val);
            self.heads.remove(&u_head_val);
            v_path.extend(&mut self.nodes, u_path);
            return true;
        }

        // Both tails: reverse the 2-node path if it is shorter or equal, then attach
        if u_is_tail && v_is_tail {
            if self.is_single_edge_path(&u_path)
                && u_path.len(&self.nodes) <= v_path.len(&self.nodes)
            {
                self.heads.remove(&u_head_val);
                self.tails.remove(&u_tail_val);
                self.tails.remove(&v_tail_val);

                let rev_u = u_path.reverse(&mut self.nodes);
                let new_tail_val = self.nodes[rev_u.tail.0 as usize].gene_value;
                v_path.extend(&mut self.nodes, rev_u);
                self.tails.insert(new_tail_val);
                return true;
            }
        }

        false
    }

    fn handle_path_merge(&mut self, u_id: NodeId, v_id: NodeId) -> bool {
        let u_path = self.get_path_from_node(u_id);
        let v_path = self.get_path_from_node(v_id);

        if u_path.head == v_path.head {
            return false; // Cycle prevention check
        }

        let is_u_path_edge = self.is_single_edge_path(&u_path);
        let is_v_path_edge = self.is_single_edge_path(&v_path);

        if is_u_path_edge && is_v_path_edge {
            self.handle_single_edge_merge(u_id, v_id, u_path, v_path);
            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge (path single edge)"
            );
            return true;
        }

        let u_len = u_path.len(&self.nodes);
        let v_len = v_path.len(&self.nodes);
        let u_head_val = self.nodes[u_path.head.0 as usize].gene_value;
        let u_tail_val = self.nodes[u_path.tail.0 as usize].gene_value;
        let v_head_val = self.nodes[v_path.head.0 as usize].gene_value;
        let v_tail_val = self.nodes[v_path.tail.0 as usize].gene_value;
        let u_is_head = u_id == u_path.head;
        let u_is_tail = u_id == u_path.tail;
        let v_is_head = v_id == v_path.head;
        let v_is_tail = v_id == v_path.tail;

        // Subcase A: u_tail -> v_head
        if u_is_tail && v_is_head {
            self.tails.remove(&u_tail_val);
            self.heads.remove(&v_head_val);
            u_path.extend(&mut self.nodes, v_path);
            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge (path merge A)"
            );
            return true;
        }

        // Subcase B: v_tail -> u_head
        if v_is_tail && u_is_head {
            self.tails.remove(&v_tail_val);
            self.heads.remove(&u_head_val);
            v_path.extend(&mut self.nodes, u_path);
            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge (path merge B)"
            );
            return true;
        }

        // Subcase C: both are tails (u_tail & v_tail) -> Reverse smaller path and extend
        if u_is_tail && v_is_tail {
            self.tails.remove(&u_tail_val);
            self.tails.remove(&v_tail_val);

            if u_len <= v_len {
                let rev_u = u_path.reverse(&mut self.nodes);
                let merged = v_path.extend(&mut self.nodes, rev_u);
                let new_tail_val = self.nodes[merged.tail.0 as usize].gene_value;
                self.tails.insert(new_tail_val);
                self.heads.remove(&u_head_val);
            } else {
                let rev_v = v_path.reverse(&mut self.nodes);
                let merged = u_path.extend(&mut self.nodes, rev_v);
                let new_tail_val = self.nodes[merged.tail.0 as usize].gene_value;
                self.tails.insert(new_tail_val);
                self.heads.remove(&v_head_val);
            }

            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge ({},{}) (path merge C)",
                u_tail_val,
                v_tail_val
            );
            return true;
        }

        // Subcase D: both are heads (u_head & v_head) -> Extend u
        if u_is_head && v_is_head {
            self.heads.remove(&v_head_val);
            self.tails.remove(&u_tail_val);
            u_path.extend(&mut self.nodes, v_path);
            debug_assert!(
                self.check_integrity().is_ok(),
                "Genome invariant violated after add_edge (path merge)"
            );
            return true;
        }

        false
    }

    /// Adds a sequence of integers as a chain of edges.
    /// Validates all constraints in advance; if any edge is invalid, mutates nothing and returns false.
    pub fn add_path_sequence(&mut self, sequence: &[u32]) -> bool {
        if sequence.len() < 2 {
            return false;
        }

        // Create sequence of edges
        let mut edges = Vec::with_capacity(sequence.len() - 1);
        for i in 0..sequence.len() - 1 {
            let u = sequence[i];
            let v = sequence[i + 1];
            if u == v {
                return false; // Self-loops forbidden
            }
            edges.push((u, v));
        }

        // Dry run check
        let mut dry_run = self.clone();
        for &(u, v) in &edges {
            if !dry_run.add_edge(u, v) {
                return false; // Violation found; abort completely
            }
        }

        // If all checks passed, apply changes
        for (u, v) in edges {
            self.add_edge(u, v);
        }

        true
    }
    /// Inserts a single isolated gene as a 1-node path (both head and tail).
    /// Returns `false` if the gene already exists in the genome.
    pub fn add_single_gene_path(&mut self, gene_value: u32) -> bool {
        if self.gene_set.contains(&gene_value) {
            return false;
        }
        self.add_node(gene_value);
        self.heads.insert(gene_value);
        self.tails.insert(gene_value);
        true
    }
    pub fn print_paths(&self) {
        println!("=== Genome {} ===", self.genome_id);
        if self.heads.is_empty() {
            println!("(No active paths found)");
            return;
        }

        for &head_val in &self.heads {
            let head_id = self.gene_to_id[&head_val];
            // Reconstruct path view from head
            let mut curr = Some(head_id);
            let mut path_genes = Vec::new();
            let mut tail_val = head_val;

            while let Some(node_id) = curr {
                let node = &self.nodes[node_id.0 as usize];
                path_genes.push(node.gene_value);
                tail_val = node.gene_value;
                curr = node.next;
            }

            let path_obj = Path::new(head_id, self.gene_to_id[&tail_val]);
            let len = path_obj.len(&self.nodes);

            println!(
                "\tPath [Head: {}, Tail: {}, Length: {}]:\n\t {:?}",
                head_val, tail_val, len, path_genes
            );
        }
        println!("===============================");
    }

    pub fn check_integrity(&self) -> Result<(), IntegrityError> {
        let adj = self.as_adjacency_list();

        // Degree check
        for (&gene, neighbors) in &adj {
            if neighbors.len() > 2 {
                return Err(IntegrityError::DegreeExceeded {
                    gene,
                    degree: neighbors.len(),
                });
            }
        }

        // Undirected cycle check
        let mut visited: FxHashSet<u32> = FxHashSet::default();
        for &start_gene in adj.keys() {
            if visited.contains(&start_gene) {
                continue;
            }

            let mut stack: Vec<(u32, Option<u32>)> = vec![(start_gene, None)];
            while let Some((curr, parent)) = stack.pop() {
                visited.insert(curr);

                for &neighbor in &adj[&curr] {
                    if Some(neighbor) == parent {
                        continue;
                    }
                    if visited.contains(&neighbor) {
                        return Err(IntegrityError::CycleDetected { gene: neighbor });
                    }
                    stack.push((neighbor, Some(curr)));
                }
            }
        }

        // Internal heads / tails bookkeeping check
        if self.heads.len() != self.tails.len() {
            return Err(IntegrityError::BookkeepingMismatch {
                details: format!(
                    "heads count ({}) does not match tails count ({})",
                    self.heads.len(),
                    self.tails.len()
                ),
            });
        }

        for (&gene, neighbors) in &adj {
            let in_heads = self.heads.contains(&gene);
            let in_tails = self.tails.contains(&gene);

            match neighbors.len() {
                1 => {
                    // Must be in strictly one of heads or tails (XOR)
                    if in_heads == in_tails {
                        return Err(IntegrityError::BookkeepingMismatch {
                            details: format!(
                                "degree-1 gene {gene} must be in exactly one of heads or tails (in_heads={in_heads}, in_tails={in_tails})"
                            ),
                        });
                    }
                }
                2 => {
                    if in_heads || in_tails {
                        return Err(IntegrityError::BookkeepingMismatch {
                            details: format!(
                                "degree-2 internal gene {gene} cannot be in heads or tails (in_heads={in_heads}, in_tails={in_tails})"
                            ),
                        });
                    }
                }
                _ => {} // Degree 0 (isolated) or already caught in Pass 1
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extract_sequence(genome: &Genome, any_gene_in_path: u32) -> Vec<u32> {
        let node_id = genome.gene_to_id[&any_gene_in_path];
        let path = genome.get_path_from_node(node_id);
        path.get_sequence(&genome.nodes)
    }

    #[test]
    fn node_addition() {
        let mut g1 = Genome::new("g1");
        let node = 1;
        g1.add_node(node);
        assert_eq!(g1.num_genes(), 1);
    }
    #[test]
    fn edge_addition_both_new() {
        let mut g1 = Genome::new("g1");
        g1.add_edge(0, 1);
        assert_eq!(g1.num_genes(), 2);
    }
    #[test]
    fn edge_addition_single_new() {
        let mut g1 = Genome::new("g1");
        g1.add_edge(0, 1);
        g1.add_edge(1, 2);
        assert_eq!(g1.num_genes(), 3);
        assert_eq!(g1.heads.len(), 1);
    }
    #[test]
    fn path_merge_head_head() {
        let mut g1 = Genome::new("g1");
        assert!(g1.add_path_sequence(&[1, 2]));
        assert!(g1.add_path_sequence(&[3, 4, 5]));

        // Both 1 and 3 are heads
        assert!(g1.add_edge(1, 3));
        // Verify head and tail bookkeeping sets are consistent
        assert_eq!(g1.heads.len(), 1);
        assert_eq!(g1.tails.len(), 1);
        assert!(g1.heads.contains(&1));
        assert!(g1.tails.contains(&5));
    }
    #[test]
    fn path_merge_tail_tail() {
        let mut g1 = Genome::new("g1");
        assert!(g1.add_path_sequence(&[1, 2]));
        assert!(g1.add_path_sequence(&[3, 4, 5]));
        assert!(g1.add_edge(2, 5));

        // Verify the exact node order from head to tail
        let seq = extract_sequence(&g1, 2);
        assert_eq!(seq, vec![3, 4, 5, 2, 1]);

        // Verify head and tail bookkeeping sets are consistent
        assert_eq!(g1.heads.len(), 1);
        assert_eq!(g1.tails.len(), 1);
        assert!(g1.heads.contains(&3));
        assert!(g1.tails.contains(&1));
    }
    #[test]
    fn path_merge_head_tail() {
        let mut g1 = Genome::new("g1");
        assert!(g1.add_path_sequence(&[1, 2]));
        assert!(g1.add_path_sequence(&[3, 4, 5]));
        assert!(g1.add_edge(1, 5));

        // Verify the exact node order from head to tail
        let seq = extract_sequence(&g1, 2);
        assert_eq!(seq, vec![3, 4, 5, 1, 2]);

        // Verify head and tail bookkeeping sets are consistent
        assert_eq!(g1.heads.len(), 1);
        assert_eq!(g1.tails.len(), 1);
        assert!(g1.heads.contains(&3));
        assert!(g1.tails.contains(&2));
    }
    #[test]
    fn test_as_adjacency_list() {
        let mut g = Genome::new("g_adj");
        assert!(g.add_path_sequence(&[1, 2, 3]));
        g.add_node(99); // Degree-0 isolated node

        let adj = g.as_adjacency_list();

        assert_eq!(adj.len(), 4);
        assert_eq!(adj[&1], FxHashSet::from_iter([2]));
        assert_eq!(adj[&2], FxHashSet::from_iter([1, 3]));
        assert_eq!(adj[&3], FxHashSet::from_iter([2]));
        assert!(adj[&99].is_empty());
    }

    #[test]
    fn check_valid_path_forest() {
        let mut g = Genome::new("G");
        assert!(g.add_path_sequence(&[1, 2, 3, 4]));
        assert!(g.check_integrity().is_ok())
    }
}
