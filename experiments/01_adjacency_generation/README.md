# Experiment 01 — Adjacency Generation

## Overview

This experiment constructs generalized weighted adjacency graphs from a collection of [UNIMOG](https://wwww.cebitec.uni-bielefeld.de/bibiserv.cebitec.uni-bielefeld.de/dcj@id=dcj_manual.html) genome representation.

The goal is to study how the choice of window size affects the construction of adjacency graphs. Instead of considering only pairs of consecutive  (i.e. window size of size 2), the generalized adjacency model considers genes occurring together within sliding windows of configurable size.

For each input genome, the resulting graph represents the relationships between genes, with edge weights indicating how frequently each pair occurs across the genome collection.

## Methodology

The experiment follows these steps:

1. **Input retrieval:** Locate all supported UNIMOG genome files in the configured input directory.
2. **Genome parsing:** Parse each genome arrangement and extract its chromosomes.
3. **Adjacency construction:** Generate weighted adjacency relationships using the configured window sizes.
4. **Graph aggregation:** In case the input contains more than one genome, we combine the adjacency relationships across the input genomes.
5. **Output generation:** Write one weighted adjacency graph per organism and window size in CSV format.

### Window sizes

The experiment evaluates the window sizes specified in `configs/experiment.toml`.

For a window of size **n**, each sliding window contributes one count to every distinct unordered pair of genes occurring within that window.

Repeated occurrences of the same pair within a single window are counted only once.

A window size of 2 corresponds to the conventional weighted adjacency graph model.

## Input data

The input directory is configured in `configs/experiment.toml`.

Expected input files:

- UNIMOG files (`.unimog`)
- UNIMOG text files (`.unimog.txt`)

Each file represents a genome arrangement.

## Configuration

The experiment is configured through `configs/experiment.toml`.

Relevant parameters:

| Parameter | Description |
|---|---|
| `inputs.directory` | Directory containing input genome files |
| `adjacency.window_sizes` | Window sizes to evaluate |
| `output.directory` | Base directory for generated results |

## Running the experiment

From the repository root:

```bash
cargo run -p adjacency-generation
```

## Output

Generated graphs are stored under:

```text
results/
└── adjacency_graphs/
    ├── window_2/
    │   ├── genus_A.csv
    │   └── genus_B.csv
    ├── window_3/
    ├── window_4/
    └── window_5/
```

Each CSV file contains three columns:

| Column | Description |
|---|---|
| `source` | First gene identifier |
| `target` | Second gene identifier |
| `weight` | Number of occurrences of the gene pair |

Edges are represented as undirected pairs, with gene identifiers stored in normalized order.

## Reproducibility

To reproduce the experiment, use the same input genome files and configuration parameters.

The configuration file records the window sizes and input/output directories used for a run.

## Implementation

This experiment uses the `panhuihuitla-core` crate for genome parsing, adjacency graph construction, and CSV serialization.