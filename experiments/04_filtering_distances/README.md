# Experiment 04 — Pangenome Filtering and Distance Analysis

## Overview

This experiment investigates the effect of removing small constituent genomes from reconstructed ancestral pangenomes.

It builds upon the results of [Experiment 03](03_ancestral_pangenomes/README.md) for, which reconstructs ancestral pangenomes through weighted adjacency graphs and MST peeling.

The experiment consists of two sequential but independently executable stages:

1. Pangenome postprocessing: Identify and remove small constituent genomes from the reconstructed ancestral pangenomes.

2. Distance matrix construction: Compute pairwise distances between the resulting pangenomes using UNIMOG.

The goal is to reatain the biggest genomes n terms of number of genes before performinf downstream distance analysis.

## Methodology

### 1. Median-based genome filtering
Filtering is performed independently for each peeled pangenome. For a given pangenome $P = \{G_1, G_2, G_k\}$ let $|V(G_i)|$ be the number of genes in the constituent genome $G_i$.

We calculate the median gene count across all constituent genomes:
$$ Q_2 = \operatorname{median}(|V(G_1)|, |V(G_2)|, \dots |V(G_k)|)$$

A genome $G_i$ is retained if and only if :
$$|V(G_i)| > Q_2 $$

Thus, genomes with gene counts equal to or below the median are excluded. 

Note that this threshold is recalculated for every given pangenome. Consequently, different pangenomes may have different filtering thresholds.

## 2. Distance Computation

Following filtering, pairwise distances of all leaves and ancestors for each window size are computed using dcj-id distance in UNIMOG.

