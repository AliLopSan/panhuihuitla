# Computational Experiments

This directory contains the computational experiments developed for **PanHuihuitla**, a framework for the reconstruction of ancestral pangenomes.

**Explore the project:** [Open the interactive Panhuihuitla Dashboard](https://alilopsan.github.io/panhuihuitla/)

The experiments investigate different stages of pangenome inference, from the construction of weighted adjacency graphs to the reconstruction of pangenomes and ancestral genomic structures using maximum spanning tree (MST)-based methods.

Each experiment combines two complementary components:

- **Rust implementation:** executes computational procedures, processes input data, and generates experimental results.
- **Python analysis and visualization:** processes generated results and produces visual representations to support exploration, comparison, and interpretation.

Experiments are organized independently while sharing reusable functionality through the `panhuihuitla-core` crate.

## About the name

[Huihuitla](https://gdn.iib.unam.mx/diccionario/huihuitla/168501) is a transitive verb that comes from Nahuatl[^1]. One of its meanings is to gather weeds or herbs by hand without pulling them out, or to pull them out by the root.

The name reflects the central idea behind PanHuihuitla: reconstructing **pan**genomes by identifying and connecting relationships between genes across genomes. Just as the verb describes an action involving multiple elements, the project brings genomic relationships together to infer shared evolutionary structures.

[^1]: Nahuatl is an Indigenous language of the Uto-Aztecan family, spoken in central and western Mexico. Read more about the [Nahuatl language](https://www.britannica.com/topic/Nahuatl-language).

## Experimental pipeline

The current experimental framework is organized into three main computational experiments:

```text
Input genomes (UNIMOG)
        |
        v
01 — Adjacency Generation
        |
        v
Weighted adjacency graphs
        |
        v
02 — MST Peeling
        |
        v
Inferred pangenomes
        |
        v
03 — Ancestral Pangenomes
        |
        v
Ancestral genomic reconstruction
```

Each experiment has its own computational implementation, configuration, and analysis tools.

### 01 — Adjacency Generation

**Directory:** `01_adjacency_generation/`

Constructs weighted adjacency graphs from genome arrangements encoded in UNIMOG format.

The experiment evaluates generalized adjacency construction using different sliding-window sizes. A window size of 2 provides the conventional adjacency baseline, while larger windows capture relationships between genes occurring within broader genomic neighborhoods.

- **Rust:** genome parsing, generalized adjacency construction, graph aggregation, and CSV serialization.
- **Python:** analysis and visualization of the generated adjacency graphs.

See [`01_adjacency_generation/README.md`](01_adjacency_generation/README.md) for methodology, configuration, execution instructions, and analysis tools.

### 02 — MST Peeling

**Directory:** `02_mst_peeling/`

Performs pangenome inference from the weighted adjacency graphs generated in Experiment 01.

The inference pipeline combines an initial minimum spanning tree (MST)-based assignment with a refinement procedure. Results are validated and exported in UNIMOG format.

The experiment processes graphs independently for each window size, allowing the resulting pangenomes to be compared.

- **Rust:** graph loading, MST-based inference, refinement, integrity validation, and UNIMOG serialization.
- **Python:** analysis and visualization of the inferred pangenomes and experimental results.

See [`02_mst_peeling/README.md`](02_mst_peeling/README.md) for methodology, configuration, execution instructions, and analysis tools.

### 03 — Ancestral Pangenomes

**Directory:** `03_ancestral_pangenomes/`

Extends the pangenome inference framework towards ancestral reconstruction using weighted adjacency graphs.

The experiment investigates the inference of ancestral pangenomes through an MST-based peeling strategy, followed by additional processing stages to reconstruct ancestral genomic structures.

The pipeline is organized into four stages:

1. **Preprocessing:** preparation and cleaning of weighted adjacency data.
2. **MST peeling:** inference based on minimum spanning tree decomposition.
3. **Multiplicity analysis:** determination of ancestral adjacency multiplicities.
4. **Steinerization:** reconstruction of ancestral genomic structures.

- **Rust:** implementation and orchestration of the ancestral pangenome inference pipeline.
- **Python:** analysis and visualization of experimental results.

See [`03_ancestral_pangenomes/`](03_ancestral_pangenomes/) for the experiment implementation and configuration.

## Interactive dashboard

PanHuihuitla includes an interactive web dashboard for exploring phylogenetic relationships and experimental results.

**[Launch the Panhuihuitla Dashboard](https://alilopsan.github.io/panhuihuitla/)**

The dashboard provides:

- Interactive visualization of phylogenetic trees.
- Exploration of inferred ancestral and extant genomic relationships.
- Visualization of experimental summaries and gene distributions.
- Interactive selection of phylogenetic nodes and experimental parameters.

The dashboard is implemented using React and Vite and is deployed through GitHub Pages.

Its source code is maintained in [`dashboards/`](../dashboards/).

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
│   ├── src/
│   ├── python/
│   └── results/
│
└── 03_ancestral_pangenomes/
    ├── Cargo.toml
    ├── configs/
    ├── src/
    └── results/
```

The interactive dashboard is maintained separately:

```text
dashboards/
├── package.json
├── vite.config.js
├── public/
└── src/
```

Each experiment maintains its own configuration, source code, documentation, and generated results. Shared functionality is implemented in the core crate.

## Running the experiments

The experiments are members of the root Cargo workspace and can be executed independently from the repository root.

For the initial computational workflow:

```bash
cargo run -p adjacency-generation
cargo run -p mst-peeling
```

Experiment 02 requires the adjacency graphs generated by Experiment 01.

Experiment 03 has its own configuration and execution pipeline. Refer to its configuration files and implementation for input requirements and execution details.

Python scripts are executed separately to analyze and visualize experimental results. Refer to the corresponding experiment documentation for script-specific instructions and dependencies.

## Shared implementation

The experiments rely on the `panhuihuitla-core` crate, located in `crates/panhuihuitla-core/`.

This crate provides reusable data structures, genome parsing and serialization, adjacency graph operations, and pangenome inference algorithms.

Experiment-specific execution logic and analysis scripts remain within their respective directories. This keeps the core implementation independent of experimental workflows and visualization tools.

## Results and reproducibility

Generated results are stored within the corresponding experiment directory, under `results/`.

Configuration files in each experiment's `configs/` directory specify input parameters and output locations.

For reproducibility, retain the configuration files and input datasets associated with each experimental run. When comparing results, record any changes to input data, parameters, algorithm implementations, or analysis scripts.

## Development

To build and test the Rust workspace from the repository root:

```bash
cargo check --workspace
cargo test --workspace
```

Python dependencies and execution instructions are documented within each experiment's Python analysis directory or README.

The dashboard can be built independently from the `dashboards/` directory:

```bash
cd dashboards
npm install
npm run build
```

Deployment is automated through GitHub Actions whenever changes are pushed to `main.
