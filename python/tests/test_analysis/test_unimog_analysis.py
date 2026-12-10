
import pytest

from panhuihuitla.analysis import analyze_pangenome
from panhuihuitla.io import UnimogGenome
from panhuihuitla.io import UnimogPangenome


def test_analyze_pangenome():
    """Calculate pangenome statistics from constituent genomes."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome(
                gene_ids={1, 2, 3, 4},
                path_lengths=(2, 2),
            ),
            UnimogGenome(
                gene_ids={2, 3, 4, 5},
                path_lengths=(3, 1),
            ),
            UnimogGenome(
                gene_ids={2, 3, 6},
                path_lengths=(2, 1),
            ),
        ),
    )

    statistics = analyze_pangenome(pangenome)

    assert statistics.number_of_genomes == 3
    assert statistics.pangenome_size == 6
    assert statistics.core_genome_size == 2
    assert statistics.accessory_genome_size == 4

    assert statistics.genes_per_genome == (4, 4, 3)

    assert statistics.path_lengths_per_genome == (
        (2, 2),
        (3, 1),
        (2, 1),
    )


def test_analyze_pangenome_with_empty_core():
    """A pangenome can have no genes shared by every genome."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome(
                gene_ids={1, 2},
                path_lengths=(2,),
            ),
            UnimogGenome(
                gene_ids={3, 4},
                path_lengths=(2,),
            ),
        ),
    )

    statistics = analyze_pangenome(pangenome)

    assert statistics.pangenome_size == 4
    assert statistics.core_genome_size == 0
    assert statistics.accessory_genome_size == 4


def test_analyze_pangenome_rejects_empty_pangenome():
    """The name says it all."""
    pangenome = UnimogPangenome(
        name="empty_organism",
        window_size=2,
        genomes=(),
    )

    with pytest.raises(ValueError):
        analyze_pangenome(pangenome)
