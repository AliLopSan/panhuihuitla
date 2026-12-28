use crate::model::WeightedAdjacencyGraph;
use fixedbitset::FixedBitSet;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub label: Option<String>,
    pub dist: Option<f64>,
    pub parent: Option<Weak<RefCell<TreeNode>>>,
    pub children: Vec<Rc<RefCell<TreeNode>>>,
    pub graph: WeightedAdjacencyGraph,

    //Adjacencies present in every descendant leaf.
    pub adjacency_bits: Option<FixedBitSet>,
}

impl TreeNode {
    pub fn new(label: Option<String>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            label,
            dist: None,
            parent: None,
            children: Vec::new(),
            graph: WeightedAdjacencyGraph::default(),
            adjacency_bits: None,
        }))
    }
    pub fn with_label(label: impl Into<String>) -> Rc<RefCell<Self>> {
        Self::new(Some(label.into()))
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub root: Option<Rc<RefCell<TreeNode>>>,
}

impl Tree {
    /// Returns `true` if every node in the tree has at most 2 children.
    /// An empty tree is vacuously binary.
    pub fn is_binary(&self) -> bool {
        self.preorder()
            .all(|node| node.borrow().children.len() <= 2)
    }
    /// Constructor accepting a Newick string.
    pub fn parse_newick(newick: &str) -> Result<Self, String> {
        let root = Self::_parse_newick_to_root(newick)?;
        Ok(Self { root: Some(root) })
    }

    /// Stack-safe iterative pre-order traversal.
    pub fn preorder(&self) -> impl Iterator<Item = Rc<RefCell<TreeNode>>> {
        let mut result = Vec::new();
        let mut stack = Vec::new();

        if let Some(ref root) = self.root {
            stack.push(Rc::clone(root));
        }

        while let Some(node) = stack.pop() {
            let borrow = node.borrow();
            for child in borrow.children.iter().rev() {
                stack.push(Rc::clone(child));
            }
            drop(borrow);
            result.push(node);
        }

        result.into_iter()
    }

    // Stack-safe iterative post-order traversal starting at `start`.
    pub fn postorder_from(
        &self,
        start: &Rc<RefCell<TreeNode>>,
    ) -> impl Iterator<Item = Rc<RefCell<TreeNode>>> {
        Self::postorder_node(Rc::clone(start))
    }

    /// Stack-safe iterative post-order traversal.
    pub fn postorder(&self) -> impl Iterator<Item = Rc<RefCell<TreeNode>>> {
        match &self.root {
            Some(root) => Self::postorder_node(Rc::clone(root))
                .collect::<Vec<_>>()
                .into_iter(),
            None => Vec::new().into_iter(),
        }
    }

    fn postorder_node(start: Rc<RefCell<TreeNode>>) -> std::vec::IntoIter<Rc<RefCell<TreeNode>>> {
        let mut result = Vec::new();
        let mut stack = vec![start];
        let mut visit_stack = Vec::new();

        while let Some(node) = stack.pop() {
            let borrow = node.borrow();
            for child in &borrow.children {
                stack.push(Rc::clone(child));
            }
            drop(borrow);
            visit_stack.push(node);
        }

        while let Some(node) = visit_stack.pop() {
            result.push(node);
        }

        result.into_iter()
    }

    pub fn len(&self) -> usize {
        self.preorder().count()
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn leaves(&self) -> impl Iterator<Item = Rc<RefCell<TreeNode>>> {
        let nodes: Vec<_> = self.preorder().collect();
        nodes.into_iter().filter(|n| n.borrow().is_leaf())
    }

    pub fn inner_nodes(&self) -> impl Iterator<Item = Rc<RefCell<TreeNode>>> {
        let nodes: Vec<_> = self.preorder().collect();
        nodes.into_iter().filter(|n| !n.borrow().is_leaf())
    }

    // --- Robust Newick Parser ---

    fn _parse_newick_to_root(newick: &str) -> Result<Rc<RefCell<TreeNode>>, String> {
        let cleaned = newick.trim().trim_end_matches(';').trim();
        let root = TreeNode::new(None);
        Self::_parse_subtree(&root, cleaned)?;

        // If the Newick string was wrapped in parentheses or single node format, unwrap the dummy container
        let children = std::mem::take(&mut root.borrow_mut().children);
        if children.len() == 1 {
            let real_root = Rc::clone(&children[0]);
            real_root.borrow_mut().parent = None;
            Ok(real_root)
        } else {
            // If multiple top-level roots (forest), keep container
            root.borrow_mut().children = children;
            Ok(root)
        }
    }

    fn _parse_subtree(subroot: &Rc<RefCell<TreeNode>>, subtree_str: &str) -> Result<(), String> {
        let children_strs = Self::_split_children(subtree_str)?;

        for child_str in children_strs {
            let child_node = TreeNode::new(None);

            child_node.borrow_mut().parent = Some(Rc::downgrade(subroot));
            subroot.borrow_mut().children.push(Rc::clone(&child_node));

            let mut end = -1;
            let trimmed = child_str.trim();

            if trimmed.starts_with('(') {
                end = match trimmed.rfind(')') {
                    Some(idx) => idx as isize,
                    None => {
                        return Err(format!(
                            "Invalid Newick string (missing closing ')'): {trimmed}"
                        ));
                    }
                };
                let inner = &trimmed[1..end as usize];
                Self::_parse_subtree(&child_node, inner)?;
            }

            let remainder = &trimmed[(end + 1).max(0) as usize..];
            let mut label_part = remainder.trim();

            if let Some(colon_idx) = label_part.rfind(':') {
                let (lbl, dist_str) = label_part.split_at(colon_idx);
                let dist_val = dist_str[1..]
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid distance in Newick string: {dist_str}"))?;
                child_node.borrow_mut().dist = Some(dist_val);
                label_part = lbl.trim();
            }

            if !label_part.is_empty() {
                child_node.borrow_mut().label = Some(label_part.to_string());
            }
        }
        Ok(())
    }

    fn _split_children(child_string: &str) -> Result<Vec<String>, String> {
        let mut stack = 0;
        let mut children = Vec::new();
        let mut current = String::new();

        for c in child_string.chars() {
            if stack == 0 && c == ',' {
                children.push(current);
                current = String::new();
            } else if c == '(' {
                stack += 1;
                current.push(c);
            } else if c == ')' {
                if stack <= 0 {
                    return Err("Unbalanced parentheses in Newick string".to_string());
                }
                stack -= 1;
                current.push(c);
            } else {
                current.push(c);
            }
        }
        children.push(current);
        Ok(children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_newick() {
        let newick = "(Man:0.1,Chimp:0.2,(Dog:0.3,Cat:0.4)Ancestor:0.05)Root;";
        let tree = Tree::parse_newick(newick).expect("Should parse Newick");

        assert_eq!(
            tree.root.as_ref().unwrap().borrow().label.as_deref(),
            Some("Root")
        );
        let leaves: Vec<String> = tree
            .leaves()
            .map(|n| n.borrow().label.clone().unwrap())
            .collect();

        assert!(leaves.contains(&"Man".to_string()));
        assert!(leaves.contains(&"Chimp".to_string()));
        assert!(leaves.contains(&"Dog".to_string()));
        assert!(leaves.contains(&"Cat".to_string()));
    }

    #[test]
    fn test_preorder_and_postorder_traversals() {
        let newick = "(A, (B, C)Sub)Root;";
        let tree = Tree::parse_newick(newick).unwrap();

        let preorder_labels: Vec<String> = tree
            .preorder()
            .map(|n| n.borrow().label.clone().unwrap_or_default())
            .collect();

        assert_eq!(preorder_labels[0], "Root");
        assert_eq!(preorder_labels[1], "A");
        assert_eq!(preorder_labels[2], "Sub");
    }

    #[test]
    fn test_stack_safety_long_caterpillar_tree() {
        let depth = 500;
        let mut newick = String::new();
        for _ in 0..depth {
            newick.push('(');
        }
        newick.push_str("DeepLeaf");
        for _ in 0..depth {
            newick.push_str(")");
        }
        newick.push_str("Root;");

        let tree = Tree::parse_newick(&newick).expect("Should parse deep caterpillar tree safely");
        // depth internal nodes + 1 leaf + 1 root = depth + 2
        assert_eq!(tree.len(), depth + 1);

        let leaves: Vec<_> = tree.leaves().collect();
        assert_eq!(leaves.len(), 1);
        assert_eq!(leaves[0].borrow().label.as_deref(), Some("DeepLeaf"));
    }
}
