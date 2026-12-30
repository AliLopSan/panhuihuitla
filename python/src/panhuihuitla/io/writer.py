"""Writers for UNIMOG-formatted genome data."""

import os
import tempfile
from collections.abc import Collection
from pathlib import Path


def write_filtered_unimog_file(
    input_path: Path,
    output_path: Path,
    retained_genome_ids: Collection[str],
) -> None:
    """Write selected genome records from a UNIMOG file.

    Records are selected by their genome identifier, defined as the text
    following the leading ``>`` in a record header. The original records
    are copied without reconstructing their contents, preserving their
    order and text.

    The output is first written to a temporary file in the destination
    directory. It replaces the destination only after all requested
    genome identifiers have been found and validated.

    Args:
        input_path: Path to the original UNIMOG file.
        output_path: Path where the filtered UNIMOG file will be written.
        retained_genome_ids: Genome identifiers to retain.

    Raises:
        FileNotFoundError: If the input file does not exist.
        ValueError: If the input and output paths are identical, a record
            has an empty or duplicate identifier, or a requested genome
            identifier is absent from the input file.
        OSError: If reading or writing the files fails.
    """
    input_path = Path(input_path)
    output_path = Path(output_path)
    retained_ids = set(retained_genome_ids)

    if input_path.resolve() == output_path.resolve():
        raise ValueError("Input and output paths must be different.")

    output_path.parent.mkdir(parents=True, exist_ok=True)

    seen_ids: set[str] = set()
    written_ids: set[str] = set()
    temporary_path: Path | None = None

    try:
        with (
            input_path.open("r", encoding="utf-8", newline="") as source,
            tempfile.NamedTemporaryFile(
                mode="w",
                encoding="utf-8",
                newline="",
                dir=output_path.parent,
                prefix=f".{output_path.name}.",
                suffix=".tmp",
                delete=False,
            ) as destination,
        ):
            temporary_path = Path(destination.name)
            retain_current_record = False

            for line in source:
                if line.startswith(">"):
                    genome_id = line[1:].strip()

                    if not genome_id:
                        raise ValueError(f"Empty genome identifier in {input_path}.")

                    if genome_id in seen_ids:
                        raise ValueError(
                            f"Duplicate genome identifier {genome_id!r} in {input_path}."
                        )

                    seen_ids.add(genome_id)
                    retain_current_record = genome_id in retained_ids

                    if retain_current_record:
                        destination.write(line)
                        written_ids.add(genome_id)

                elif retain_current_record:
                    destination.write(line)

        missing_ids = retained_ids - seen_ids

        if missing_ids:
            missing = ", ".join(sorted(missing_ids))
            raise ValueError(
                f"Requested genome identifiers were not found in {input_path}: {missing}"
            )

        os.replace(temporary_path, output_path)
        temporary_path = None

    finally:
        if temporary_path is not None:
            temporary_path.unlink(missing_ok=True)
