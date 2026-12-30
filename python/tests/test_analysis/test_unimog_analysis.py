import pytest

from panhuihuitla.analysis import analyze_pangenome
from panhuihuitla.analysis.unimog import analyze_unimog_file
from panhuihuitla.io import UnimogGenome
from panhuihuitla.io import UnimogPangenome
from panhuihuitla.io.reader import read_unimog_file


def test_analyze_pangenome():
    """Calculate pangenome statistics from constituent genomes."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome(
                genome_id="test_organisms_window_2_0",
                gene_ids={1, 2, 3, 4},
                path_lengths=(2, 2),
            ),
            UnimogGenome(
                genome_id="test_organism_window_2_1",
                gene_ids={2, 3, 4, 5},
                path_lengths=(3, 1),
            ),
            UnimogGenome(
                genome_id="test_organism_window_2_2",
                gene_ids={2, 3, 6},
                path_lengths=(2, 1),
            ),
        ),
    )

    statistics = analyze_pangenome(pangenome)

    assert statistics.number_of_genomes == 3
    assert statistics.pangenome_size == 6
    assert statistics.core_size == 2
    assert statistics.shell_size == 4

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
                genome_id="test_organism_window_2_0",
                gene_ids={1, 2},
                path_lengths=(2,),
            ),
            UnimogGenome(
                genome_id="test_organism_window_2_1",
                gene_ids={3, 4},
                path_lengths=(2,),
            ),
        ),
    )

    statistics = analyze_pangenome(pangenome)

    assert statistics.pangenome_size == 4
    assert statistics.core_size == 0
    assert statistics.shell_size == 4


def test_analyze_pangenome_rejects_empty_pangenome():
    """The name says it all."""
    pangenome = UnimogPangenome(
        name="empty_organism",
        window_size=2,
        genomes=(),
    )

    with pytest.raises(ValueError):
        analyze_pangenome(pangenome)


def test_analyze_unimog_file(tmp_path):
    """Single peeled pangenome test."""
    unimog_file = tmp_path / "organism_window_2_peeled.unimog"

    unimog_file.write_text(">organism_window_2_0\n1 2 | 3 4\n>organism_window_2_1\n2 3 | 4 5\n")

    result = analyze_unimog_file(unimog_file)

    assert result.organism == "organism"
    assert result.window_size == 2

    assert result.statistics.number_of_genomes == 2
    assert result.statistics.pangenome_size == 5
    assert result.statistics.core_size == 3
    assert result.statistics.shell_size == 2
    assert result.statistics.genes_per_genome == (4, 4)
    assert result.statistics.path_lengths_per_genome == (
        (2, 2),
        (2, 2),
    )
    pangenome = read_unimog_file(unimog_file)

    assert tuple(genome.genome_id for genome in pangenome.genomes) == (
        "organism_window_2_0",
        "organism_window_2_1",
    )
