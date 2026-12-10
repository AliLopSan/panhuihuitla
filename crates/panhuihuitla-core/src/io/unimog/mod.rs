pub mod reader;
pub mod writer;

// Reader exports
pub use reader::{
    accumulate_generalized_adjacencies,
    parse_unimog_reader,
    read_unimog_file,
    AdjacencyGenome,
    UnimogError,
};

// Writer exports
pub use writer::{
    write_unimog_file,
    write_unimog_writer,
};