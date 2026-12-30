# Computational Experiments

This directory contains the computational experiments developed for **PanHuihuitla**, a framework for pangenome inference through peeling.

The experiments investigate different stages of the inference pipeline, from the construction of weighted adjacency graphs to phylogenetically informed ancestral adjacency inference and pangenome reconstruction using minimum spanning tree (MST)-based methods.

Each experiment combines two complementary components:

- **Rust implementation**: executes computational procedures, processes input data, and generates experimental results.
- **Python analysis and visualization**: processes generated results and produces visual representations to support exploration, comparison, and interpretation.

Each experiment is organized independently, while sharing reusable functionality through the `panhuihuitla-core` crate.

## Experimental pipeline

The experimental workflow currently consists of three stages:

```text
Input genomes (UNIMOG)
       |
       v
01 — Adjacency Generation
       |
       v
Weighted adjacency graphs (CSV)
       |
       +--------------------------+
       |                          |
       v                          v
02 — MST Peeling          03 — Ancestral Pangenomes
       |                          |
       v                          v
Inferred pangenomes       Ancestral weighted adjacency
(UNIMOG)                  graphs (CSV)
                                  |
                                  v
                            MST Peeling
                                  |
                                  v
                         Ancestral pangenomes
                              (UNIMOG)
                                  |
                                  v
                     04 - Filtering
                          and DCJ-id Distance
                          Calculation

```

Experiment 02 explores direct pangenome inference from the adjacency graphs generated in Experiment 01. Experiment 03 investigates an alternative, phylogenetically informed workflow in which ancestral adjacency graphs are constructed before applying MST peeling.

### 01 — Adjacency Generation

**Directory:** `01_adjacency_generation/`

Constructs weighted adjacency graphs from genome arrangements encoded in UNIMOG format.

The experiment evaluates generalized adjacency construction using different sliding-window sizes. A window size of 2 provides the conventional adjacency baseline, while larger windows capture relationships between genes occurring within broader genomic neighborhoods.

- **Rust**: genome parsing, generalized adjacency construction, graph aggregation, and CSV serialization.
- **Python**: analysis and visualization of the generated adjacency graphs.

See [`01_adjacency_generation/README.md`](01_adjacency_generation/README.md) for methodology, configuration, and execution instructions.

### 02 — MST Peeling

**Directory:** `02_mst_peeling/`

Performs pangenome inference directly from the weighted adjacency graphs generated in Experiment 01.

The inference pipeline combines an initial minimum spanning tree (MST)-based assignment with a refinement procedure. Results are validated and exported in UNIMOG format.

The experiment processes graphs independently for each window size, allowing the resulting pangenomes to be compared.

- **Rust**: graph loading, MST-based inference, refinement, integrity validation, and UNIMOG serialization.
- **Python**: analysis and visualization of the inferred pangenomes and experimental results.

See [`02_mst_peeling/README.md`](02_mst_peeling/README.md) for methodology, configuration, and execution instructions.

### 03 — Ancestral Pangenomes

**Directory:** `03_ancestral_pangenomes/`

Investigates phylogenetically informed ancestral adjacency inference using weighted adjacency graphs generated in Experiment 01.

Given a phylogenetic tree in Newick format and the adjacency graphs associated with its leaves, the experiment constructs adjacency graphs for internal ancestors through a process called **steinerization**.

The workflow consists of four stages:

1. **Adjacency preprocessing**: normalizes leaf-level adjacency contributions so that each genome contributes at most one count to each adjacency, independently for every window size.
2. **Steinerization**: infers unweighted adjacency graphs for every internal ancestor using the leaf adjacency information and the phylogenetic tree.
3. **Multiplicity retrieval**: computes generalized adjacency weights through a bottom-up traversal of the phylogenetic tree, using the weights already available at the leaves and combining contributions from descendant nodes.
4. **MST peeling**: applies the MST peeling procedure to the resulting generalized weighted adjacency graphs, independently for each ancestor and window size.

The separation between steinerization and multiplicity retrieval allows alternative ancestral adjacency inference and weighting strategies to be investigated independently.

- **Rust**: adjacency preprocessing, phylogenetic tree processing, steinerization, multiplicity computation, and MST peeling integration.
- **Python**: analysis and visualization of ancestral adjacency graphs and experimental results.

See [`03_ancestral_pangenomes/README.md`](03_ancestral_pangenomes/README.md) for methodology, configuration, and execution instructions.

### 04 - Filtering and Distance Calculation

This step is under construction.

## Repository structure

```text
experiments/
├── README.md
│
├── 01_adjacency_generation/
│   ├── Cargo.toml
│   ├── README.md
│   ├── configs/
│   ├── src/
│   ├── python/
│   └── results/
│
├── 02_mst_peeling/
│   ├── Cargo.toml
│   ├── README.md
│   ├── configs/
│   ├── python/
│   ├── src/
│   └── results/
└── 03_ancestral_pangenomes/
|   ├── Cargo.toml
|   ├── README.md
|   ├── configs/
|   ├── python/
|   ├── src/
|   ├── tests/
|    └── results/
│
└── 04_filtering_distances/
    ├── analysis/
    ├── configs/
    ├── scripts/
    ├── tests/
    └── results/
```

Each experiment contains its own configuration, source code, documentation, and generated results. Additional directories may be introduced as the implementation evolves.

## Running the experiments

The experiments are members of the root Cargo workspace and can be executed independently from the repository root.

To run the existing direct inference pipeline:

```bash
cargo run -p adjacency-generation
cargo run -p mst-peeling
```

To run the ancestral inference workflow:

```bash
cargo run -p adjacency-generation
cargo run -p ancestral-pangenomes
```

Experiment 02 and Experiment 03 both depend on the adjacency graphs generated by Experiment 01. Experiment 03 additionally requires a phylogenetic tree in Newick format.

For experiment-specific execution instructions, refer to the corresponding README.

## Shared implementation

The experiments rely on the `panhuihuitla-core` crate, located in `crates/panhuihuitla-core/`.

This crate provides reusable data structures, genome parsing and serialization, adjacency graph operations, and pangenome inference algorithms.

Experiment-specific code is kept separate from the core implementation. This allows the same algorithms and data structures to be reused across different experimental configurations without duplicating their implementation.

## Results and reproducibility

Generated results are stored within the corresponding experiment directory, under `results/`.

Configuration files in each experiment's `configs/` directory specify the input parameters and output locations.

For reproducibility, retain the configuration files and input datasets associated with each experimental run. When comparing results, record changes to input data, parameters, and algorithm implementations.

Intermediate results should be organized by processing stage, particularly when experiments involve multiple transformations of the same input data.

Generated results and large intermediate datasets should not be committed to version control unless explicitly required for reproducibility or documentation.

## Development

To build and test the workspace from the repository root:

```bash
cargo check --workspace
cargo test --workspace
```

For experiment-specific documentation and configuration details, consult the corresponding README.