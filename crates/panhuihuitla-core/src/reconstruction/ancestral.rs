/// Ancestral tracking of adjacencies.
///
/// Reconstructs ancestral adjacencies using:
/// 1. Presence information from the two root subtrees.
/// 2. Postorder reconstruction within each root subtree.
/// 3. Assignment of inferred edges to weighted adjacency graphs.
use fixedbitset::FixedBitSet;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::rc::Rc;
use thiserror::Error;

use crate::datastructures::adjacency_index::AdjacencyIndex;
use crate::tree::{Tree, TreeNode};

/// Presence information for the two root subtrees.
#[derive(Debug, Clone)]
pub struct RootSubtreePresence {
    pub left: FixedBitSet,
    pub right: FixedBitSet,
}

/// Errors occurring during ancestral adjacency reconstruction.
#[derive(Debug, Error)]
pub enum AncestralError {
    #[error("Cannot reconstruct an empty tree")]
    EmptyTree,

    #[error("Given tree is not binary")]
    NonBinaryTree,

    #[error("A leaf node has no label")]
    MissingLeafLabel,

    #[error("Duplicate leaf label: {0}")]
    DuplicateLeafLabel(String),

    #[error("No adjacency bitset provided for leaf '{0}'")]
    MissingLeafBitset(String),

    #[error("Node {label:?} has {child_count} children; expected exactly two")]
    NonBinaryNode {
        label: Option<String>,
        child_count: usize,
    },

    #[error(
        "Bitset length mismatch for '{label}': \
         expected {expected}, found {found}"
    )]
    BitsetLengthMismatch {
        label: String,
        expected: usize,
        found: usize,
    },

    #[error("Ancestral bitset has not been computed for child {label:?}")]
    MissingChildBitset { label: Option<String> },

    #[error("Adjacency index has no edge at bit position {position}")]
    InvalidAdjacencyPosition { position: usize },
}

/// Validates the tree and its leaf adjacency bitsets.
///
/// Returns the expected global bitset length.
fn validate_inputs<S>(
    tree: &Tree,
    leaf_bitsets: &HashMap<String, FixedBitSet, S>,
    index: &AdjacencyIndex,
) -> Result<usize, AncestralError>
where
    S: BuildHasher,
{
    if tree.is_empty() {
        return Err(AncestralError::EmptyTree);
    }

    if !tree.is_binary() {
        return Err(AncestralError::NonBinaryTree);
    }

    let mut seen_labels = HashSet::new();
    let expected_len = index.len();

    for node in tree.preorder() {
        let borrowed = node.borrow();

        let label = borrowed.label.clone();
        let child_count = borrowed.children.len();
        let is_leaf = borrowed.is_leaf();

        drop(borrowed);

        // This reconstruction requires a strictly binary tree.
        if !is_leaf && child_count != 2 {
            return Err(AncestralError::NonBinaryNode { label, child_count });
        }

        if is_leaf {
            let label = label.ok_or(AncestralError::MissingLeafLabel)?;

            if !seen_labels.insert(label.clone()) {
                return Err(AncestralError::DuplicateLeafLabel(label));
            }

            let bits = leaf_bitsets
                .get(&label)
                .ok_or_else(|| AncestralError::MissingLeafBitset(label.clone()))?;

            if bits.len() != expected_len {
                return Err(AncestralError::BitsetLengthMismatch {
                    label,
                    expected: expected_len,
                    found: bits.len(),
                });
            }
        }
    }

    Ok(expected_len)
}

/// Calculates the union of all leaf adjacency bitsets
/// in the subtree rooted at `start`.
///
/// This represents the adjacencies present in at least
/// one descendant leaf.
fn subtree_presence<S>(
    tree: &Tree,
    start: &Rc<RefCell<TreeNode>>,
    leaf_bitsets: &HashMap<String, FixedBitSet, S>,
    expected_len: usize,
) -> Result<FixedBitSet, AncestralError>
where
    S: BuildHasher,
{
    let mut presence = FixedBitSet::with_capacity(expected_len);
    presence.grow(expected_len);

    for node in tree.postorder_from(start) {
        let borrowed = node.borrow();

        if !borrowed.is_leaf() {
            continue;
        }

        let label = borrowed
            .label
            .as_ref()
            .ok_or(AncestralError::MissingLeafLabel)?;

        let bits = leaf_bitsets
            .get(label)
            .ok_or_else(|| AncestralError::MissingLeafBitset(label.clone()))?;

        presence.union_with(bits);
    }

    Ok(presence)
}

/// Retrieves the adjacency bitset associated with a node.
///
/// Leaves obtain their bitsets from the external input mapping.
/// Internal nodes obtain their previously reconstructed bitsets.
fn bitset_for_node<S>(
    node: &Rc<RefCell<TreeNode>>,
    leaf_bitsets: &HashMap<String, FixedBitSet, S>,
) -> Result<FixedBitSet, AncestralError>
where
    S: BuildHasher,
{
    let borrowed = node.borrow();

    if borrowed.is_leaf() {
        let label = borrowed
            .label
            .as_ref()
            .ok_or(AncestralError::MissingLeafLabel)?;

        leaf_bitsets
            .get(label)
            .cloned()
            .ok_or_else(|| AncestralError::MissingLeafBitset(label.clone()))
    } else {
        borrowed
            .adjacency_bits
            .clone()
            .ok_or_else(|| AncestralError::MissingChildBitset {
                label: borrowed.label.clone(),
            })
    }
}

/// Reconstructs the adjacency bitset of an internal node.
///
/// For each bit position:
///
/// - Both children present: preserve the adjacency.
/// - Neither child present: discard the adjacency.
/// - Exactly one child present: preserve it only if the
///   opposite root subtree contains that adjacency.
///
/// Formula:
///
/// A(x) = (A(u) AND A(v))
///        OR ((A(u) XOR A(v)) AND U(other_subtree)).
fn reconstruct_node_adjacencies(
    left: &FixedBitSet,
    right: &FixedBitSet,
    other_presence: &FixedBitSet,
) -> Result<FixedBitSet, AncestralError> {
    let n = left.len();

    if right.len() != n {
        return Err(AncestralError::BitsetLengthMismatch {
            label: "<right child>".into(),
            expected: n,
            found: right.len(),
        });
    }

    if other_presence.len() != n {
        return Err(AncestralError::BitsetLengthMismatch {
            label: "<other root subtree>".into(),
            expected: n,
            found: other_presence.len(),
        });
    }

    // Common adjacencies: left AND right.
    let mut common = left.clone();
    common.intersect_with(right);

    // Union of the children.
    let mut mixed = left.clone();
    mixed.union_with(right);

    // Remove common adjacencies to obtain XOR.
    mixed.difference_with(&common);

    // Keep mixed adjacencies present in the opposite subtree.
    mixed.intersect_with(other_presence);

    // Combine common and surviving mixed adjacencies.
    common.union_with(&mixed);

    Ok(common)
}

/// Assigns actual ancestral edges to a node's weighted graph.
///
/// Each inferred adjacency initially receives weight 1.
/// Multiplicities are computed in a later pipeline stage.
fn assign_adjacencies(
    node: &Rc<RefCell<TreeNode>>,
    bits: &FixedBitSet,
    index: &AdjacencyIndex,
) -> Result<(), AncestralError> {
    // Resolve all bit positions before modifying the graph.
    let edges = bits
        .ones()
        .map(|position| {
            index
                .edge_at(position)
                .ok_or(AncestralError::InvalidAdjacencyPosition { position })
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut borrowed = node.borrow_mut();

    borrowed.graph.clear();

    for edge in edges {
        borrowed.graph.insert(edge, 1);
    }

    Ok(())
}

/// Reconstructs all internal nodes of one root subtree.
///
/// The traversal is postorder, so both children have already
/// been reconstructed when their parent is processed.
fn reconstruct_subtree<S>(
    tree: &Tree,
    start: &Rc<RefCell<TreeNode>>,
    other_presence: &FixedBitSet,
    leaf_bitsets: &HashMap<String, FixedBitSet, S>,
    index: &AdjacencyIndex,
) -> Result<(), AncestralError>
where
    S: BuildHasher,
{
    for node in tree.postorder_from(start) {
        let children = node.borrow().children.clone();

        // Leaf adjacency bitsets are provided externally.
        if children.is_empty() {
            continue;
        }

        let left_bits = bitset_for_node(&children[0], leaf_bitsets)?;

        let right_bits = bitset_for_node(&children[1], leaf_bitsets)?;

        // Apply the reconstruction rule.
        let ancestral_bits = reconstruct_node_adjacencies(&left_bits, &right_bits, other_presence)?;

        // Store the reconstructed bitset.
        node.borrow_mut().adjacency_bits = Some(ancestral_bits.clone());

        // Assign the corresponding actual graph edges.
        assign_adjacencies(&node, &ancestral_bits, index)?;
    }

    Ok(())
}

/// Reconstructs the ancestral adjacencies of a binary tree.
///
/// The two root subtrees are processed independently.
/// Each subtree uses the presence information of the other
/// root subtree when resolving mixed adjacencies.
///
/// The root itself receives the intersection of the final
/// adjacency bitsets of its two children.
///
/// Each leaf bitset must use the same global AdjacencyIndex.
pub fn reconstruct_ancestral_adjacencies<S>(
    tree: &Tree,
    leaf_bitsets: &HashMap<String, FixedBitSet, S>,
    index: &AdjacencyIndex,
) -> Result<(), AncestralError>
where
    S: BuildHasher,
{
    // Validate all inputs before modifying the tree.
    let expected_len = validate_inputs(tree, leaf_bitsets, index)?;

    let root = tree.root.as_ref().ok_or(AncestralError::EmptyTree)?;

    let root_children = root.borrow().children.clone();

    if root_children.len() != 2 {
        return Err(AncestralError::NonBinaryNode {
            label: root.borrow().label.clone(),
            child_count: root_children.len(),
        });
    }

    // Stage 1: Calculate the presence information
    // of the two root subtrees.
    let context = RootSubtreePresence {
        left: subtree_presence(tree, &root_children[0], leaf_bitsets, expected_len)?,

        right: subtree_presence(tree, &root_children[1], leaf_bitsets, expected_len)?,
    };

    // Stage 2: Reconstruct the left root subtree
    // using the presence information of the right subtree.
    reconstruct_subtree(tree, &root_children[0], &context.right, leaf_bitsets, index)?;

    // Stage 3: Reconstruct the right root subtree
    // using the presence information of the left subtree.
    reconstruct_subtree(tree, &root_children[1], &context.left, leaf_bitsets, index)?;

    // Stage 4: Reconstruct the root using the intersection
    // of its two reconstructed children.
    let left_bits = bitset_for_node(&root_children[0], leaf_bitsets)?;

    let right_bits = bitset_for_node(&root_children[1], leaf_bitsets)?;

    let mut root_bits = left_bits;
    root_bits.intersect_with(&right_bits);

    root.borrow_mut().adjacency_bits = Some(root_bits.clone());

    assign_adjacencies(root, &root_bits, index)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    // -----------------------------------------------------------------
    // Test helpers
    // -----------------------------------------------------------------

    fn bitset(len: usize, positions: &[usize]) -> FixedBitSet {
        let mut bits = FixedBitSet::with_capacity(len);
        bits.grow(len);

        for &position in positions {
            bits.insert(position);
        }

        bits
    }

    fn set_bits(bits: &FixedBitSet) -> Vec<usize> {
        bits.ones().collect()
    }

    fn make_node(label: Option<&str>) -> Rc<RefCell<TreeNode>> {
        Rc::new(RefCell::new(TreeNode {
            label: label.map(str::to_owned),
            dist: None,
            parent: None,
            children: Vec::new(),
            graph: Default::default(),
            adjacency_bits: None,
        }))
    }

    fn attach(parent: &Rc<RefCell<TreeNode>>, child: &Rc<RefCell<TreeNode>>) {
        child.borrow_mut().parent = Some(Rc::downgrade(parent));
        parent.borrow_mut().children.push(Rc::clone(child));
    }

    fn make_tree(root: Rc<RefCell<TreeNode>>) -> Tree {
        Tree { root: Some(root) }
    }

    fn make_two_leaf_tree(first_label: Option<&str>, second_label: Option<&str>) -> Tree {
        let root = make_node(Some("root"));
        let first = make_node(first_label);
        let second = make_node(second_label);

        attach(&root, &first);
        attach(&root, &second);

        make_tree(root)
    }

    fn make_test_index() -> AdjacencyIndex {
        AdjacencyIndex::from_edges([(1, 2), (2, 3), (3, 4), (4, 5)])
    }

    // -----------------------------------------------------------------
    // AdjacencyIndex tests
    // -----------------------------------------------------------------

    #[test]
    fn adjacency_index_is_canonical_sorted_and_deduplicated() {
        let index = AdjacencyIndex::from_edges([(3, 2), (1, 2), (2, 3), (5, 4), (7, 7)]);

        assert_eq!(index.edges(), &[(1, 2), (2, 3), (4, 5)]);

        assert_eq!(index.index_of(2, 1), Some(0));
        assert_eq!(index.index_of(3, 2), Some(1));
        assert_eq!(index.index_of(5, 4), Some(2));
        assert_eq!(index.index_of(8, 9), None);
    }

    // -----------------------------------------------------------------
    // Bitset reconstruction tests
    // -----------------------------------------------------------------

    #[test]
    fn common_adjacencies_are_preserved() {
        let left = bitset(4, &[0, 1]);
        let right = bitset(4, &[0, 2]);
        let other_presence = bitset(4, &[]);

        let result = reconstruct_node_adjacencies(&left, &right, &other_presence).unwrap();

        // Position 0 occurs in both children.
        // Positions 1 and 2 are mixed, but absent from the other subtree.
        assert_eq!(set_bits(&result), vec![0]);
    }

    #[test]
    fn mixed_adjacencies_survive_when_present_in_other_subtree() {
        let left = bitset(4, &[0, 1]);
        let right = bitset(4, &[0, 2]);

        // The other subtree contains positions 1 and 2.
        let other_presence = bitset(4, &[1, 2]);

        let result = reconstruct_node_adjacencies(&left, &right, &other_presence).unwrap();

        assert_eq!(set_bits(&result), vec![0, 1, 2]);
    }

    #[test]
    fn mixed_adjacencies_are_removed_when_absent_from_other_subtree() {
        let left = bitset(4, &[0, 1]);
        let right = bitset(4, &[0, 2]);

        let other_presence = bitset(4, &[3]);

        let result = reconstruct_node_adjacencies(&left, &right, &other_presence).unwrap();

        assert_eq!(set_bits(&result), vec![0]);
    }

    #[test]
    fn empty_children_produce_an_empty_result() {
        let left = bitset(4, &[]);
        let right = bitset(4, &[]);
        let other_presence = bitset(4, &[0, 1, 2, 3]);

        let result = reconstruct_node_adjacencies(&left, &right, &other_presence).unwrap();

        assert!(result.ones().next().is_none());
    }

    #[test]
    fn bitset_length_mismatch_is_rejected() {
        let left = bitset(4, &[0]);
        let right = bitset(3, &[0]);
        let other_presence = bitset(4, &[0]);

        let result = reconstruct_node_adjacencies(&left, &right, &other_presence);

        assert!(matches!(
            result,
            Err(AncestralError::BitsetLengthMismatch { .. })
        ));
    }

    // -----------------------------------------------------------------
    // Subtree presence tests
    // -----------------------------------------------------------------

    #[test]
    fn subtree_presence_is_the_union_of_descendant_leaves() {
        let root = make_node(Some("root"));
        let internal = make_node(Some("internal"));
        let leaf_a = make_node(Some("A"));
        let leaf_b = make_node(Some("B"));

        attach(&root, &internal);
        attach(&internal, &leaf_a);
        attach(&internal, &leaf_b);

        let tree = make_tree(root);

        let leaf_bitsets = HashMap::from([
            ("A".to_owned(), bitset(4, &[0, 1])),
            ("B".to_owned(), bitset(4, &[1, 2])),
        ]);

        let presence = subtree_presence(&tree, &internal, &leaf_bitsets, 4).unwrap();

        assert_eq!(set_bits(&presence), vec![0, 1, 2]);
    }

    // -----------------------------------------------------------------
    // Input validation tests
    // -----------------------------------------------------------------

    #[test]
    fn empty_tree_is_rejected() {
        let tree = Tree { root: None };
        let leaf_bitsets = HashMap::new();
        let index = make_test_index();

        let result = validate_inputs(&tree, &leaf_bitsets, &index);

        assert!(matches!(result, Err(AncestralError::EmptyTree)));
    }

    #[test]
    fn non_binary_node_is_rejected() {
        let root = make_node(Some("root"));
        let child = make_node(Some("A"));

        attach(&root, &child);

        let tree = make_tree(root);
        let leaf_bitsets = HashMap::from([("A".to_owned(), bitset(4, &[0]))]);
        let index = make_test_index();

        let result = validate_inputs(&tree, &leaf_bitsets, &index);

        assert!(matches!(result, Err(AncestralError::NonBinaryNode { .. })));
    }

    #[test]
    fn missing_leaf_label_is_rejected() {
        let tree = make_two_leaf_tree(None, Some("B"));

        let leaf_bitsets = HashMap::from([("B".to_owned(), bitset(4, &[0]))]);
        let index = make_test_index();

        let result = validate_inputs(&tree, &leaf_bitsets, &index);

        assert!(matches!(result, Err(AncestralError::MissingLeafLabel)));
    }

    #[test]
    fn duplicate_leaf_labels_are_rejected() {
        let tree = make_two_leaf_tree(Some("A"), Some("A"));

        let leaf_bitsets = HashMap::from([("A".to_owned(), bitset(4, &[0]))]);
        let index = make_test_index();

        let result = validate_inputs(&tree, &leaf_bitsets, &index);

        assert!(matches!(
            result,
            Err(AncestralError::DuplicateLeafLabel(label))
                if label == "A"
        ));
    }

    #[test]
    fn missing_leaf_bitset_is_rejected() {
        let tree = make_two_leaf_tree(Some("A"), Some("B"));

        let leaf_bitsets = HashMap::from([("A".to_owned(), bitset(4, &[0]))]);
        let index = make_test_index();

        let result = validate_inputs(&tree, &leaf_bitsets, &index);

        assert!(matches!(
            result,
            Err(AncestralError::MissingLeafBitset(label))
                if label == "B"
        ));
    }

    #[test]
    fn leaf_bitset_length_mismatch_is_rejected() {
        let tree = make_two_leaf_tree(Some("A"), Some("B"));

        let leaf_bitsets = HashMap::from([
            ("A".to_owned(), bitset(4, &[0])),
            ("B".to_owned(), bitset(3, &[0])),
        ]);
        let index = make_test_index();

        let result = validate_inputs(&tree, &leaf_bitsets, &index);

        assert!(matches!(
            result,
            Err(AncestralError::BitsetLengthMismatch {
                label,
                expected: 4,
                found: 3,
            }) if label == "B"
        ));
    }

    // -----------------------------------------------------------------
    // Full reconstruction test
    // -----------------------------------------------------------------

    #[test]
    fn reconstructs_both_root_subtrees_independently() {
        // Tree:
        //
        //              root
        //             /    \
        //            a      b
        //           / \    / \
        //          A   B  C   D

        let root = make_node(Some("root"));
        let a = make_node(Some("a"));
        let b = make_node(Some("b"));

        let leaf_a = make_node(Some("A"));
        let leaf_b = make_node(Some("B"));
        let leaf_c = make_node(Some("C"));
        let leaf_d = make_node(Some("D"));

        attach(&root, &a);
        attach(&root, &b);

        attach(&a, &leaf_a);
        attach(&a, &leaf_b);

        attach(&b, &leaf_c);
        attach(&b, &leaf_d);

        let tree = make_tree(Rc::clone(&root));

        let index = make_test_index();

        let leaf_bitsets = HashMap::from([
            ("A".to_owned(), bitset(4, &[0, 1])),
            ("B".to_owned(), bitset(4, &[0, 2])),
            ("C".to_owned(), bitset(4, &[0, 1, 3])),
            ("D".to_owned(), bitset(4, &[0, 3])),
        ]);

        reconstruct_ancestral_adjacencies(&tree, &leaf_bitsets, &index).unwrap();

        // Left subtree:
        // A = {0, 1}
        // B = {0, 2}
        // Presence in the opposite subtree = {0, 1, 3}
        // Result = {0, 1}
        assert_eq!(
            set_bits(a.borrow().adjacency_bits.as_ref().unwrap()),
            vec![0, 1]
        );

        // Right subtree:
        // C = {0, 1, 3}
        // D = {0, 3}
        // Presence in the opposite subtree = {0, 1, 2}
        // Result = {0, 1, 3}
        assert_eq!(
            set_bits(b.borrow().adjacency_bits.as_ref().unwrap()),
            vec![0, 1, 3]
        );

        // Root rule assumed in the implementation:
        // intersection of the two reconstructed root children.
        // {0, 1} ∩ {0, 1, 3} = {0, 1}
        assert_eq!(
            set_bits(root.borrow().adjacency_bits.as_ref().unwrap()),
            vec![0, 1]
        );
    }
}
