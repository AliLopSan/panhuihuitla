"""Genome filtering based on the median gene count."""

from dataclasses import dataclass
from pathlib import Path
from statistics import median

from panhuihuitla.io.models import UnimogPangenome
from panhuihuitla.io.reader import read_unimog_file
from panhuihuitla.io.writer import write_filtered_unimog_file


@dataclass(frozen=True)
class FilteringResult:
    """Summary of filtering one UNIMOG file."""

    input_path: Path
    output_path: Path
    retained_genome_ids: tuple[str, ...]


def filter_mst_peeling_results(
    input_directory: Path,
    output_directory: Path,
) -> tuple[FilteringResult, ...]:
    """Filter all peeled UNIMOG files in an MST peeling results directory.

    Each pangenome is filtered independently using its median gene count.
    The original directory structure is preserved in the output directory.
    """
    input_directory = Path(input_directory)
    output_directory = Path(output_directory)

    input_files = sorted(input_directory.glob("window_*/*_peeled.unimog"))

    if not input_files:
        raise FileNotFoundError(f"No peeled UNIMOG files found in {input_directory}.")

    results = []

    for input_path in input_files:
        pangenome = read_unimog_file(input_path)

        expected_window_directory = f"window_{pangenome.window_size}"
        if input_path.parent.name != expected_window_directory:
            raise ValueError(
                f"Window size mismatch for {input_path}: "
                f"the file declares window size {pangenome.window_size}, "
                f"but its parent directory is {input_path.parent.name!r}."
            )

        retained_genome_ids = filter_pangenome(pangenome)

        relative_path = input_path.relative_to(input_directory)
        output_path = output_directory / relative_path

        write_filtered_unimog_file(
            input_path=input_path,
            output_path=output_path,
            retained_genome_ids=set(retained_genome_ids),
        )

        results.append(
            FilteringResult(
                input_path=input_path,
                output_path=output_path,
                retained_genome_ids=retained_genome_ids,
            )
        )

    return tuple(results)


def filter_pangenome(
    pangenome: UnimogPangenome,
) -> tuple[str, ...]:
    """Return genome identifiers with more genes than the median.

    The median is calculated independently for each pangenome.
    Gene counts represent the number of distinct gene identifiers
    in each constituent genome.
    """
    if not pangenome.genomes:
        raise ValueError("Cannot filter a pangenome without genomes.")

    gene_counts = {genome.genome_id: len(genome.gene_ids) for genome in pangenome.genomes}

    threshold = median(gene_counts.values())

    retained_genome_ids = tuple(
        genome_id for genome_id, gene_count in gene_counts.items() if gene_count > threshold
    )

    if not retained_genome_ids:
        raise ValueError(
            f"Filtering removed every genome from pangenome "
            f"{pangenome.name!r} (window size {pangenome.window_size}). "
            f"Median gene count: {threshold}."
        )

    return retained_genome_ids
