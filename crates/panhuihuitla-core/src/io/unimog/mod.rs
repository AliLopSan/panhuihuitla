pub mod reader;
pub mod writer;

// Re-export key items so existing imports like `io::unimog::{read_unimog_file, AdjacencyGenome}`
// continue to work without breaking callers or examples.
pub use reader::{
    accumulate_generalized_adjacencies, parse_unimog_reader, read_unimog_file, AdjacencyGenome, UnimogError,
};