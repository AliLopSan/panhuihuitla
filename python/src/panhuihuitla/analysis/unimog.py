
from dataclasses import dataclass

from panhuihuitla.io.models import UnimogPangenome


@dataclass
class PangenomeStatistics:
    """A dataclass for pangenome basic statistics."""
    number_of_genomes: int
    pangenome_size: int
    core_genome_size: int
    accessory_genome_size: int
    genes_per_genome: tuple[int, ...]
    path_lengths_per_genome: tuple[tuple[int, ...], ...]


def analyze_pangenome(
    pangenome: UnimogPangenome,
) -> PangenomeStatistics:
    """Calculate basic statistics for a pangenome."""
    if not pangenome.genomes:
        raise ValueError(
            "Cannot analyze a pangenome without constituent genomes."
        )

    gene_sets = [genome.gene_ids for genome in pangenome.genomes]

    # All distinct genes found in at least one genome.
    pangenome_genes = set.union(*gene_sets)

    # Distinct genes found in every genome.
    core_genes = set.intersection(*gene_sets)

    return PangenomeStatistics(
        number_of_genomes=len(pangenome.genomes),
        pangenome_size=len(pangenome_genes),
        core_genome_size=len(core_genes),
        accessory_genome_size=len(pangenome_genes - core_genes),
        genes_per_genome=tuple(
            len(genome.gene_ids)
            for genome in pangenome.genomes
        ),
        path_lengths_per_genome=tuple(
            genome.path_lengths
            for genome in pangenome.genomes
        ),
    )
