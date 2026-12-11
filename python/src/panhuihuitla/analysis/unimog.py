
from dataclasses import dataclass
from pathlib import Path

from panhuihuitla.io.reader import read_unimog_file

from panhuihuitla.io.models import UnimogPangenome


@dataclass
class PangenomeStatistics:
    """A dataclass for pangenome basic statistics."""
    number_of_genomes: int
    pangenome_size: int
    core_size: int
    shell_size: int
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
        core_size=len(core_genes),
        shell_size=len(pangenome_genes - core_genes),
        genes_per_genome=tuple(
            len(genome.gene_ids)
            for genome in pangenome.genomes
        ),
        path_lengths_per_genome=tuple(
            genome.path_lengths
            for genome in pangenome.genomes
        ),
    )

@dataclass(frozen=True)
class PangenomeAnalysisResult:
    organism: str
    window_size: int
    statistics: PangenomeStatistics


def analyze_unimog_file(path: str | Path) -> PangenomeAnalysisResult:
    """Read and analyze a single peeled UNIMOG file."""
    pangenome = read_unimog_file(path)
    statistics = analyze_pangenome(pangenome)

    return PangenomeAnalysisResult(
        organism=pangenome.name,
        window_size=pangenome.window_size,
        statistics=statistics,
    )
