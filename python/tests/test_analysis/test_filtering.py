from pathlib import Path

import pytest

from panhuihuitla.analysis import filtering
from panhuihuitla.analysis.filtering import filter_mst_peeling_results
from panhuihuitla.analysis.filtering import filter_pangenome
from panhuihuitla.io import UnimogGenome
from panhuihuitla.io import UnimogPangenome


def test_filter_pangenome_retains_genomes_above_median():
    """Retain only genomes with more genes than the median."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome("genome_0", {1, 2}, (2,)),
            UnimogGenome("genome_1", {1, 2, 3, 4}, (4,)),
            UnimogGenome("genome_2", {1, 2, 3, 4, 5, 6}, (6,)),
            UnimogGenome("genome_3", {1, 2, 3, 4, 5, 6, 7, 8}, (8,)),
        ),
    )

    retained = filter_pangenome(pangenome)

    # Median = (4 + 6) / 2 = 5.
    assert retained == ("genome_2", "genome_3")


def test_filter_pangenome_with_odd_number_of_genomes():
    """Calculate the median for an odd number of genomes."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome("genome_0", {1, 2}, (2,)),
            UnimogGenome("genome_1", {1, 2, 3, 4}, (4,)),
            UnimogGenome("genome_2", {1, 2, 3, 4, 5, 6}, (6,)),
        ),
    )

    retained = filter_pangenome(pangenome)

    # Median = 4.
    assert retained == ("genome_2",)


def test_filter_pangenome_excludes_genomes_equal_to_median():
    """Genomes whose gene count equals the median are excluded."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome("genome_0", {1, 2}, (2,)),
            UnimogGenome("genome_1", {1, 2, 3, 4}, (4,)),
            UnimogGenome("genome_2", {1, 2, 3, 4}, (4,)),
            UnimogGenome("genome_3", {1, 2, 3, 4, 5, 6}, (6,)),
        ),
    )

    retained = filter_pangenome(pangenome)

    # Median = 4. Only genome_3 is strictly above it.
    assert retained == ("genome_3",)


def test_filter_pangenome_counts_distinct_gene_ids():
    """Repeated occurrences do not increase the distinct gene count."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome("genome_0", {1, 2}, (5,)),
            UnimogGenome("genome_1", {1, 2, 3}, (6,)),
            UnimogGenome("genome_2", {1, 2, 3, 4}, (8,)),
        ),
    )

    retained = filter_pangenome(pangenome)

    # Distinct gene counts are 2, 3, 4; median = 3.
    assert retained == ("genome_2",)


def test_filter_pangenome_rejects_empty_pangenome():
    """An empty pangenome cannot be filtered."""
    pangenome = UnimogPangenome(
        name="empty_organism",
        window_size=2,
        genomes=(),
    )

    with pytest.raises(ValueError, match="without genomes"):
        filter_pangenome(pangenome)


def test_filter_pangenome_rejects_empty_selection():
    """Filtering raises an error when no genome is above the median."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome("genome_0", {1, 2, 3}, (3,)),
            UnimogGenome("genome_1", {1, 2, 3}, (3,)),
            UnimogGenome("genome_2", {1, 2, 3}, (3,)),
        ),
    )

    with pytest.raises(ValueError, match="removed every genome"):
        filter_pangenome(pangenome)


def test_filter_pangenome_preserves_original_genome_order():
    """Retained identifiers follow the original genome order."""
    pangenome = UnimogPangenome(
        name="test_organism",
        window_size=2,
        genomes=(
            UnimogGenome("genome_0", {1, 2, 3, 4, 5}, (5,)),
            UnimogGenome("genome_1", {1, 2}, (2,)),
            UnimogGenome("genome_2", {1, 2, 3, 4}, (4,)),
            UnimogGenome("genome_3", {1, 2, 3}, (3,)),
        ),
    )

    retained = filter_pangenome(pangenome)

    # Median = 3.5; genome_0 and genome_2 survive.
    assert retained == ("genome_0", "genome_2")


def test_filter_mst_peeling_results_processes_all_files(
    tmp_path: Path,
    monkeypatch,
) -> None:
    """Does the function processes all files?."""
    input_directory = tmp_path / "input"
    output_directory = tmp_path / "output"

    first_file = input_directory / "window_2" / "first_peeled.unimog"
    second_file = input_directory / "window_3" / "second_peeled.unimog"

    first_file.parent.mkdir(parents=True)
    second_file.parent.mkdir(parents=True)
    first_file.touch()
    second_file.touch()

    pangenomes = {
        first_file: UnimogPangenome(
            name="first",
            window_size=2,
            genomes=(),
        ),
        second_file: UnimogPangenome(
            name="second",
            window_size=3,
            genomes=(),
        ),
    }

    monkeypatch.setattr(
        filtering,
        "read_unimog_file",
        lambda path: pangenomes[path],
    )

    monkeypatch.setattr(
        filtering,
        "filter_pangenome",
        lambda pangenome: (f"{pangenome.name}_genome_0",),
    )

    written_files = []

    def fake_writer(input_path, output_path, retained_genome_ids):
        written_files.append((input_path, output_path, retained_genome_ids))

    monkeypatch.setattr(
        filtering,
        "write_filtered_unimog_file",
        fake_writer,
    )

    results = filter_mst_peeling_results(
        input_directory,
        output_directory,
    )

    assert len(results) == 2

    assert results[0].input_path == first_file
    assert results[0].output_path == (output_directory / "window_2" / "first_peeled.unimog")
    assert results[0].retained_genome_ids == ("first_genome_0",)

    assert results[1].input_path == second_file
    assert results[1].output_path == (output_directory / "window_3" / "second_peeled.unimog")

    assert written_files == [
        (
            first_file,
            output_directory / "window_2" / "first_peeled.unimog",
            {"first_genome_0"},
        ),
        (
            second_file,
            output_directory / "window_3" / "second_peeled.unimog",
            {"second_genome_0"},
        ),
    ]


def test_filter_mst_peeling_results_raises_when_no_files_exist(
    tmp_path: Path,
) -> None:
    """Pretty self explanatory title."""
    input_directory = tmp_path / "empty"
    input_directory.mkdir()

    try:
        filter_mst_peeling_results(
            input_directory,
            tmp_path / "output",
        )
    except FileNotFoundError as error:
        assert "No peeled UNIMOG files found" in str(error)
    else:
        raise AssertionError("Expected FileNotFoundError")
