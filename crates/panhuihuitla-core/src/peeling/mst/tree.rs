#[derive(Debug, Clone)]
pub struct MstNode {
    /// Original vertex identifier in the adjacency graph.
    pub gene_id: u32,

    /// Index of the parent node in the arena.
    pub parent: Option<usize>,

    /// Indices of the children in the arena.
    pub children: Vec<usize>,

    /// Weight of the edge connecting this node to its parent.
    /// The root has no parent edge.
    pub parent_edge_weight: Option<usize>,
}

impl MstNode {
    pub fn new(
        gene_id: u32,
        parent: Option<usize>,
        parent_edge_weight: Option<usize>,
    ) -> Self {
        Self {
            gene_id,
            parent,
            children: Vec::new(),
            parent_edge_weight,
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct Mst {
    /// All nodes belonging to this tree.
    pub nodes: Vec<MstNode>,

    /// Index of the root in the arena.
    pub root: usize,
}

impl Mst {
    pub fn new(root_gene: u32) -> Self {
        let root = MstNode::new(root_gene, None, None);

        Self {
            nodes: vec![root],
            root: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn add_child(
        &mut self,
        parent_idx: usize,
        gene_id: u32,
        weight: usize,
    ) -> usize {
        let child_idx = self.nodes.len();

        let child = MstNode::new(
            gene_id,
            Some(parent_idx),
            Some(weight),
        );

        self.nodes.push(child);
        self.nodes[parent_idx].children.push(child_idx);

        child_idx
    }

    /// Returns node indices in iterative preorder.
    pub fn preorder(&self) -> Vec<usize> {
        let mut result = Vec::with_capacity(self.len());
        let mut stack = vec![self.root];

        while let Some(idx) = stack.pop() {
            result.push(idx);

            for &child in self.nodes[idx].children.iter().rev() {
                stack.push(child);
            }
        }

        result
    }

    /// Returns node indices in iterative postorder.
    /// Returns node indices in iterative postorder.
    pub fn postorder(&self) -> Vec<usize> {
        let mut result = Vec::with_capacity(self.len());
        let mut stack = vec![(self.root, false)];

        while let Some((idx, visited)) = stack.pop() {
            if visited {
                result.push(idx);
            } else {
                // Schedules this node to be processed after its children.
                stack.push((idx, true));

                // Pushes children in reverse order to preserve their
                // original insertion order during traversal.
                for &child in self.nodes[idx].children.iter().rev() {
                    stack.push((child, false));
                }
            }
        }

        result
    }

    pub fn leaves(&self) -> impl Iterator<Item = usize> + '_ {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.is_leaf())
            .map(|(idx, _)| idx)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_tree() {
        let mut mst = Mst::new(10);
        let child = mst.add_child(mst.root, 20, 5);
        mst.add_child(child, 30, 3);

        assert_eq!(mst.len(), 3);
        assert_eq!(mst.nodes[mst.root].gene_id, 10);
        assert_eq!(mst.nodes[child].gene_id, 20);
        assert_eq!(mst.nodes[child].parent, Some(mst.root));
    }

    #[test]
    fn test_tree_traversals() {
        let mut mst = Mst::new(1);
        let left = mst.add_child(mst.root, 2, 5);
        let right = mst.add_child(mst.root, 3, 4);
        mst.add_child(left, 4, 3);

        assert_eq!(mst.preorder(), vec![0, 1, 3, 2]);
        assert_eq!(mst.postorder(), vec![3, 1, 2, 0]);
    }
}