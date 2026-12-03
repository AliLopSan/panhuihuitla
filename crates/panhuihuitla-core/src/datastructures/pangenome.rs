// src/genome/pangenome.rs

use rustc_hash::FxHashSet;

use super::genome::Genome;
use crate::model::WeightedAdjacencyGraph;

#[derive(Debug, Clone)]
pub struct Pangenome {
    pangenome_id: String,
    genomes: Vec<Genome>,
    core: FxHashSet<u32>,
    core_edges: FxHashSet<(u32, u32)>,
}

impl Pangenome {
    pub fn new(
        pangenome_id: impl Into<String>,
        genomes: Vec<Genome>,
    ) -> Self {
        let mut pangenome = Self {
            pangenome_id: pangenome_id.into(),
            genomes,
            core: FxHashSet::default(),
            core_edges: FxHashSet::default(),
        };

        pangenome.recompute_properties();
        pangenome
    }

    pub fn empty(pangenome_id: impl Into<String>) -> Self {
        Self::new(pangenome_id, Vec::new())
    }

    // ---------- Getters ----------

    pub fn id(&self) -> &str {
        &self.pangenome_id
    }

    pub fn genomes(&self) -> &[Genome] {
        &self.genomes
    }

    pub fn core(&self) -> &FxHashSet<u32> {
        &self.core
    }

    pub fn core_edges(&self) -> &FxHashSet<(u32, u32)> {
        &self.core_edges
    }

    pub fn len(&self) -> usize {
        self.genomes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.genomes.is_empty()
    }

    // ---------- Collection properties ----------

    pub fn universal_gene_set(&self) -> FxHashSet<u32> {
        let mut genes = FxHashSet::default();

        for genome in &self.genomes {
            genes.extend(genome.gene_set.iter().copied());
        }

        genes
    }

    pub fn total_gene_count(&self) -> usize {
        self.universal_gene_set().len()
    }

    pub fn compute_core_genes(&self) -> FxHashSet<u32> {
        let Some(first) = self.genomes.first() else {
            return FxHashSet::default();
        };

        let mut core = first.gene_set.clone();

        for genome in self.genomes.iter().skip(1) {
            core.retain(|gene| genome.gene_set.contains(gene));

            if core.is_empty() {
                break;
            }
        }

        core
    }

    pub fn compute_core_edges(&self) -> FxHashSet<(u32, u32)> {
        let mut core_edges = FxHashSet::default();

        if self.core.len() < 2 {
            return core_edges;
        }

        for genome in &self.genomes {
            for (u, v) in genome.edges() {
                if self.core.contains(&u) && self.core.contains(&v) {
                    let edge = if u < v { (u, v) } else { (v, u) };
                    core_edges.insert(edge);
                }
            }
        }

        core_edges
    }

    fn recompute_properties(&mut self) {
        self.core = self.compute_core_genes();
        self.core_edges = self.compute_core_edges();
    }

    // ---------- Genome management ----------

    pub fn add_genome(&mut self, genome: Genome) {
        self.genomes.push(genome);
        self.recompute_properties();
    }

    pub fn remove_genome(&mut self, genome_id: &str) -> Option<Genome> {
        let index = self.genomes
            .iter()
            .position(|g| g.genome_id == genome_id)?;

        let removed = self.genomes.remove(index);
        self.recompute_properties();

        Some(removed)
    }

    pub fn replace_genome(
        &mut self,
        genome_id: &str,
        new_genome: Genome,
    ) -> Result<(), String> {
        let Some(index) = self.genomes
            .iter()
            .position(|g| g.genome_id == genome_id)
        else {
            return Err(format!(
                "Genome with ID '{genome_id}' not found"
            ));
        };

        self.genomes[index] = new_genome;
        self.recompute_properties();

        Ok(())
    }

    // ---------- Graph representation ----------

    pub fn compute_weighted_adjacencies(&self) -> WeightedAdjacencyGraph {
        let mut adjacencies = WeightedAdjacencyGraph::default();

        for genome in &self.genomes {
            for (u, v) in genome.edges() {
                let edge = if u < v { (u, v) } else { (v, u) };

                *adjacencies.entry(edge).or_insert(0) += 1;
            }
        }

        adjacencies
    }

    pub fn check_integrity(&self) -> Result<(), String> {
        if self.genomes.is_empty() {
            return Err(
                "Integrity failure: pangenome contains no genomes".to_string()
            );
        }

        for genome in &self.genomes {
            genome.check_integrity().map_err(|err| {
                format!(
                    "Genome '{}' failed integrity validation: {}",
                    genome.genome_id, err
                )
            })?;
        }

        Ok(())
    }
}