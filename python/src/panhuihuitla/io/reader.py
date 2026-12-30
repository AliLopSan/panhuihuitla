import re
from pathlib import Path

from .models import UnimogGenome
from .models import UnimogPangenome

_HEADER_PATTERN = re.compile(
    r"^(?P<organism>.+)_window_(?P<window_size>\d+)_(?P<genome_index>\d+)$"
)


class UnimogFormatError(ValueError):
    """Raised when a UNIMOG file does not follow the expected format."""


def _parse_header(header: str) -> tuple[str, int, int]:
    """Extract organism name, window size, and genome index from a header."""
    match = _HEADER_PATTERN.fullmatch(header)

    if match is None:
        raise UnimogFormatError(f"Invalid UNIMOG header: {header!r}")

    organism = match.group("organism")
    window_size = int(match.group("window_size"))
    genome_index = int(match.group("genome_index"))

    return organism, window_size, genome_index


def _parse_genome_content(content: str) -> UnimogGenome:
    """Extract distinct gene IDs and path lengths from one genome record."""
    gene_ids = set()
    path_lengths = []

    paths = content.split("|")

    if paths and not paths[-1].strip():
        paths.pop()

    for path in paths:
        entries = path.split()

        if not entries:
            raise UnimogFormatError("Encountered an empty path in a genome record.")

        try:
            genes = [int(entry) for entry in entries]
        except ValueError as error:
            raise UnimogFormatError(f"Invalid gene identifier in path: {path!r}") from error

        # The sign represents orientation, not a different gene.
        gene_ids.update(abs(gene) for gene in genes)

        # Count entries, including repeated genes.
        path_lengths.append(len(genes))

    return UnimogGenome(
        gene_ids=set(gene_ids),
        path_lengths=tuple(path_lengths),
    )


def read_unimog_file(path: str | Path) -> UnimogPangenome:
    """Read a peeled UNIMOG file into a UnimogPangenome."""
    path = Path(path)

    genomes = []
    organism_name = None
    window_size = None
    genome_indices = set()

    current_header = None
    current_content = []

    def _parse_genome_content(
        content: str,
        genome_id: str,
    ) -> UnimogGenome:
        """Extract distinct gene IDs and path lengths from one genome record."""
        gene_ids = set()
        path_lengths = []

        paths = content.split("|")

        if paths and not paths[-1].strip():
            paths.pop()

        for path in paths:
            entries = path.split()

            if not entries:
                raise UnimogFormatError("Encountered an empty path in a genome record.")

            try:
                genes = [int(entry) for entry in entries]
            except ValueError as error:
                raise UnimogFormatError(f"Invalid gene identifier in path: {path!r}") from error

            gene_ids.update(abs(gene) for gene in genes)
            path_lengths.append(len(genes))

        return UnimogGenome(
            genome_id=genome_id,
            gene_ids=gene_ids,
            path_lengths=tuple(path_lengths),
        )

    def finish_record():
        nonlocal current_header, current_content

        if current_header is None:
            return

        record_organism, record_window_size, genome_index = _parse_header(current_header)

        if organism_name != record_organism:
            raise UnimogFormatError(
                f"Unexpected organism {record_organism!r} in header {current_header!r}."
            )

        if window_size != record_window_size:
            raise UnimogFormatError(f"Inconsistent window size in header {current_header!r}.")

        if genome_index in genome_indices:
            raise UnimogFormatError(f"Duplicate genome index {genome_index}.")

        genome_indices.add(genome_index)

        content = " ".join(current_content)

        try:
            genome = _parse_genome_content(content, current_header)
        except UnimogFormatError as error:
            raise UnimogFormatError(
                f"Error parsing file '{path}', genome record '{current_header}': {error}"
            ) from error

        genomes.append(genome)

        current_header = None
        current_content = []

    with path.open("r", encoding="utf-8") as file:
        for line_number, line in enumerate(file, start=1):
            line = line.strip()

            if not line:
                continue

            if line.startswith(">"):
                finish_record()

                current_header = line[1:].strip()

                if not current_header:
                    raise UnimogFormatError(f"Empty header at line {line_number}.")

                record_organism, record_window_size, _ = _parse_header(current_header)

                if organism_name is None:
                    organism_name = record_organism
                    window_size = record_window_size

                continue

            if current_header is None:
                raise UnimogFormatError(
                    f"Genome content found before the first header at line {line_number}."
                )

            current_content.append(line)

    # Don't forget the final record: it has no following header.
    finish_record()

    if not genomes:
        raise UnimogFormatError("The UNIMOG file contains no genome records.")

    return UnimogPangenome(
        name=organism_name,
        window_size=window_size,
        genomes=tuple(genomes),
    )
