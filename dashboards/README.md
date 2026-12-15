# Experiment 02 — Organism Pangenome & Gene Distribution Explorer

Interactive web visualization built with **React**, **Recharts**, and **Anime.js** to explore per-organism results from **Experiment 02 (MST Peeling)** of the `experiments/` pipeline.

## What This App Shows

* **Experiment Overview (`ExperimentOverview.jsx`):** High-level context and summary of the Experiment 02 pangenome inference run.
* **Per-Organism Window Comparison (`OrganismChart.jsx`):** Interactive bar chart comparing inferred genome counts across sliding-window sizes (`window_size`), with custom hover tooltips and click-to-inspect selection.
* **Gene Distribution & Composition (`GeneDistribution.jsx`):** Appears on bar selection with a smooth transition, pairing animated core and shell gene counts on the left with a histogram of genes per genome across window sizes on the right.

## Expected Data Structure

Place generated JSON outputs under `public/data/experiment-02/`:

```text
public/
└── data/
    └── experiment-02/
        └── distributions/
            └── <organism>.json