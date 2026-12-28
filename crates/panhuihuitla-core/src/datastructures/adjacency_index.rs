/// This struct helps keep track of sorted adjacencies

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeRow {
    pub source: u32,
    pub target: u32,
    pub weight: u32,
}

#[inline]
pub const fn canonical_pair(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

/// Global canonical index of undirected edges across all input files.
/// Invariant: `edges` is strictly sorted and deduplicated, with `u < v`.
#[derive(Debug, Default, Clone)]
pub struct AdjacencyIndex {
    edges: Vec<(u32, u32)>,
}

impl AdjacencyIndex {
    pub fn edges(&self) -> &[(u32, u32)] {
        &self.edges
    }

    /// Returns the undirected edge associated with a bit position.
    #[inline]
    pub fn edge_at(&self, position: usize) -> Option<(u32, u32)> {
        self.edges.get(position).copied()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.edges.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }

    /// Maps an undirected `(a, b)` pair to its global bitset index.
    #[inline]
    pub fn index_of(&self, a: u32, b: u32) -> Option<usize> {
        let key = canonical_pair(a, b);
        self.edges.binary_search(&key).ok()
    }

    pub fn from_edges<I>(edges: I) -> Self
    where
        I: IntoIterator<Item = (u32, u32)>,
    {
        let mut pool: Vec<_> = edges
            .into_iter()
            .map(|(a, b)| canonical_pair(a, b))
            .filter(|(a, b)| a != b)
            .collect();

        pool.sort_unstable();
        pool.dedup();

        Self { edges: pool }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_pair_orders_endpoints() {
        assert_eq!(canonical_pair(5, 2), (2, 5));
        assert_eq!(canonical_pair(2, 5), (2, 5));
        assert_eq!(canonical_pair(3, 3), (3, 3));
    }

    #[test]
    fn builds_sorted_and_deduplicated_index() {
        let edges = vec![(3, 1), (2, 4), (1, 3), (5, 6), (4, 2), (2, 2)];

        let index = AdjacencyIndex::from_edges(edges);

        assert_eq!(index.edges(), &[(1, 3), (2, 4), (5, 6)]);
    }

    #[test]
    fn ignores_self_loops() {
        let index = AdjacencyIndex::from_edges([(1, 1), (2, 2), (3, 4)]);

        assert_eq!(index.len(), 1);
        assert_eq!(index.edges(), &[(3, 4)]);
    }

    #[test]
    fn lookup_is_independent_of_edge_orientation() {
        let index = AdjacencyIndex::from_edges([(3, 1), (2, 4)]);

        assert_eq!(index.index_of(1, 3), Some(0));
        assert_eq!(index.index_of(3, 1), Some(0));

        assert_eq!(index.index_of(2, 4), Some(1));
        assert_eq!(index.index_of(4, 2), Some(1));
    }

    #[test]
    fn lookup_returns_none_for_unknown_edges() {
        let index = AdjacencyIndex::from_edges([(1, 2), (3, 4)]);

        assert_eq!(index.index_of(5, 6), None);
        assert_eq!(index.index_of(1, 1), None);
    }

    #[test]
    fn empty_index_is_valid() {
        let index = AdjacencyIndex::from_edges([]);

        assert!(index.is_empty());
        assert_eq!(index.len(), 0);
        assert!(index.edges().is_empty());
    }

    #[test]
    fn index_is_deterministic_regardless_of_input_order() {
        let first = AdjacencyIndex::from_edges([(5, 6), (1, 3), (2, 4)]);

        let second = AdjacencyIndex::from_edges([(2, 4), (5, 6), (3, 1)]);

        assert_eq!(first.edges(), second.edges());
    }
}
