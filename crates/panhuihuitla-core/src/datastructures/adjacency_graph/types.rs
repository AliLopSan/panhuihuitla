use rustc_hash::FxHashMap;

pub type WeightedAdjacencyGraph = FxHashMap<(u32, u32), u32>;
