/// Ancestral tracking of adjacencies
use fixedbitset::FixedBitSet;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::rc::Rc;
use thiserror::Error;

use crate::tree::{Tree, TreeNode};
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
        "Bitset length mismatch for leaf '{label}': \
         expected {expected}, found {found}"
    )]
    BitsetLengthMismatch {
        label: String,
        expected: usize,
        found: usize,
    },

    #[error("Ancestral bitset has not been computed for child {label:?}")]
    MissingChildBitset { label: Option<String> },
}

/// Reconstructs the ancestral adjacency bitsets using
/// postorder traversal and bitwise intersection.
///
/// Each leaf bitset must use the same global AdjacencyIndex.
pub fn reconstruct_ancestral_adjacencies<S>(
    tree: &Tree,
    leaf_bitsets: &HashMap<String, FixedBitSet, S>,
) -> Result<(), AncestralError>
where
    S: BuildHasher,
{
    if tree.is_empty() {
        return Err(AncestralError::EmptyTree);
    }

    if !tree.is_binary() {
        return Err(AncestralError::NonBinaryTree);
    }

    // Validate the tree and leaf bitsets before reconstruction.
    let mut expected_len = None;
    let mut seen_labels = HashSet::new();

    for node in tree.preorder() {
        let (label, child_count) = {
            let borrowed = node.borrow();
            (borrowed.label.clone(), borrowed.children.len())
        };

        // Reconstruction currently requires a strictly binary tree.
        if child_count != 0 && child_count != 2 {
            return Err(AncestralError::NonBinaryNode { label, child_count });
        }

        if child_count == 0 {
            let label = label.ok_or(AncestralError::MissingLeafLabel)?;

            if !seen_labels.insert(label.clone()) {
                return Err(AncestralError::DuplicateLeafLabel(label));
            }

            let bits = leaf_bitsets
                .get(&label)
                .ok_or_else(|| AncestralError::MissingLeafBitset(label.clone()))?;

            match expected_len {
                Some(expected) if bits.len() != expected => {
                    return Err(AncestralError::BitsetLengthMismatch {
                        label,
                        expected,
                        found: bits.len(),
                    });
                }
                None => expected_len = Some(bits.len()),
                _ => {}
            }
        }
    }

    // Compute ancestral bitsets in postorder.
    for node in tree.postorder() {
        let children = node.borrow().children.clone();

        // Leaf bitsets are provided externally.
        if children.is_empty() {
            continue;
        }

        let left_bits = bitset_for_node(&children[0], leaf_bitsets)?;
        let right_bits = bitset_for_node(&children[1], leaf_bitsets)?;

        // Both children must use the same global bitset dimensions.
        if left_bits.len() != right_bits.len() {
            let label = node.borrow().label.clone().unwrap_or_default();

            return Err(AncestralError::BitsetLengthMismatch {
                label,
                expected: left_bits.len(),
                found: right_bits.len(),
            });
        }

        // Compute the ancestral intersection in place.
        let mut ancestral_bits = left_bits;
        ancestral_bits.intersect_with(&right_bits);

        // Store the result on the current internal node.
        node.borrow_mut().adjacency_bits = Some(ancestral_bits);
    }

    Ok(())
}

/// Retrieves the adjacency bitset associated with a tree node.
///
/// Leaves obtain their bitsets from the input mapping.
/// Internal nodes obtain their previously computed bitsets.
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

#[cfg(test)]
mod tests {
    use super::*;
    use fixedbitset::FixedBitSet;

    fn make_bits(len: usize, positions: &[usize]) -> FixedBitSet {
        let mut bits = FixedBitSet::with_capacity(len);

        for &position in positions {
            bits.insert(position);
        }

        bits
    }

    fn test_leaf_bitsets() -> HashMap<String, FixedBitSet> {
        HashMap::from([
            ("A".to_string(), make_bits(4, &[0, 1, 2])),
            ("B".to_string(), make_bits(4, &[0, 2, 3])),
            ("C".to_string(), make_bits(4, &[0, 1, 3])),
            ("D".to_string(), make_bits(4, &[0, 1, 2])),
        ])
    }

    fn node_bits(tree: &Tree, label: &str) -> FixedBitSet {
        let node = tree
            .preorder()
            .find(|node| node.borrow().label.as_deref() == Some(label))
            .expect("Node should exist");

        node.borrow()
            .adjacency_bits
            .clone()
            .expect("Node should have reconstructed bitset")
    }

    #[test]
    fn reconstructs_ancestral_intersections() {
        let tree = Tree::parse_newick("((A,B)AB,(C,D)CD)ROOT;").unwrap();

        let leaf_bitsets = test_leaf_bitsets();

        reconstruct_ancestral_adjacencies(&tree, &leaf_bitsets).unwrap();

        assert_eq!(
            node_bits(&tree, "AB").ones().collect::<Vec<_>>(),
            vec![0, 2]
        );

        assert_eq!(
            node_bits(&tree, "CD").ones().collect::<Vec<_>>(),
            vec![0, 1]
        );

        assert_eq!(node_bits(&tree, "ROOT").ones().collect::<Vec<_>>(), vec![0]);
    }

    #[test]
    fn rejects_missing_leaf_bitsets() {
        let tree = Tree::parse_newick("((A,B)AB,(C,D)CD)ROOT;").unwrap();

        let mut leaf_bitsets = test_leaf_bitsets();
        leaf_bitsets.remove("D");

        let result = reconstruct_ancestral_adjacencies(&tree, &leaf_bitsets);

        assert!(matches!(
            result,
            Err(AncestralError::MissingLeafBitset(label))
                if label == "D"
        ));
    }

    #[test]
    fn rejects_non_binary_nodes() {
        let tree = Tree::parse_newick("((A,B,C)POLY,D)ROOT;").unwrap();

        let leaf_bitsets = HashMap::from([
            ("A".to_string(), make_bits(4, &[0, 1])),
            ("B".to_string(), make_bits(4, &[0, 2])),
            ("C".to_string(), make_bits(4, &[0, 3])),
            ("D".to_string(), make_bits(4, &[0, 1])),
        ]);

        let result = reconstruct_ancestral_adjacencies(&tree, &leaf_bitsets);

        assert!(matches!(
            result,
            Err(AncestralError::NonBinaryTree)
        ));
    }

    #[test]
    fn rejects_inconsistent_bitset_lengths() {
        let tree = Tree::parse_newick("((A,B)AB,(C,D)CD)ROOT;").unwrap();

        let mut leaf_bitsets = test_leaf_bitsets();

        leaf_bitsets.insert("D".to_string(), make_bits(5, &[0, 1, 2]));

        let result = reconstruct_ancestral_adjacencies(&tree, &leaf_bitsets);

        assert!(matches!(
            result,
            Err(AncestralError::BitsetLengthMismatch { .. })
        ));
    }

    #[test]
    fn rejects_duplicate_leaf_labels() {
        let tree = Tree::parse_newick("((A,A)AB,(C,D)CD)ROOT;").unwrap();

        let leaf_bitsets = test_leaf_bitsets();

        let result = reconstruct_ancestral_adjacencies(&tree, &leaf_bitsets);

        assert!(matches!(
            result,
            Err(AncestralError::DuplicateLeafLabel(label))
                if label == "A"
        ));
    }
}
