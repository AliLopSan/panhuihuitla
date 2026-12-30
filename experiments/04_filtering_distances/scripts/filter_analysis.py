"""Run the genome-filtering experiment."""

import tomllib
from pathlib import Path
from typing import Any

from panhuihuitla.analysis.filtering import filter_pangenome
from panhuihuitla.io.reader import read_unimog_file
from panhuihuitla.io.writer import write_filtered_unimog_file

EXPERIMENT_DIR = Path(__file__).resolve().parent.parent
CONFIG_PATH = EXPERIMENT_DIR / "configs" / "experiment.toml"


def load_config(config_path: Path) -> dict[str, Any]:
    """Load the experiment configuration from a TOML file.

    Args:
        config_path: Path to the TOML configuration file.

    Returns:
        Parsed configuration as a dictionary.

    Raises:
        FileNotFoundError: If the configuration file does not exist.
        tomllib.TOMLDecodeError: If the file contains invalid TOML.
    """
    with config_path.open("rb") as config_file:
        return tomllib.load(config_file)


def filter_unimog_file(
    input_path: str | Path,
    output_path: str | Path,
) -> tuple[str, ...]:
    """Filter a UNIMOG file while preserving its original records.

    The pangenome is read to determine which genome identifiers to retain.
    The original file is then used to write the selected records without
    reconstructing their contents.

    Args:
        input_path: Path to the original UNIMOG file.
        output_path: Path where the filtered file will be written.

    Returns:
        Identifiers of the retained genomes, in their original order.
    """
    input_path = Path(input_path)
    output_path = Path(output_path)

    pangenome = read_unimog_file(input_path)
    retained_genome_ids = filter_pangenome(pangenome)

    write_filtered_unimog_file(
        input_path=input_path,
        output_path=output_path,
        retained_genome_ids=retained_genome_ids,
    )

    return retained_genome_ids


def main() -> None:
    """Run genome filtering across all MST peeling results."""
    config = load_config(CONFIG_PATH)

    repository_root = EXPERIMENT_DIR.parents[1]

    input_directory = repository_root / config["inputs"]["directory"]
    output_directory = repository_root / config["output"]["directory"]

    input_files = sorted(input_directory.glob("window_*/*_peeled.unimog"))

    if not input_files:
        raise FileNotFoundError(f"No peeled UNIMOG files found in {input_directory}.")

    print(f"Found {len(input_files)} UNIMOG files to filter.")

    for input_path in input_files:
        relative_path = input_path.relative_to(input_directory)
        output_path = output_directory / relative_path

        retained_genome_ids = filter_unimog_file(
            input_path=input_path,
            output_path=output_path,
        )

        print(f"Filtered {relative_path}: retained {len(retained_genome_ids)} genomes.")

    print("Genome filtering completed successfully.")


if __name__ == "__main__":
    main()
