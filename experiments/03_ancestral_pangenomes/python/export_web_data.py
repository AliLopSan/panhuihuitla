"""Export Experiment 03 results for the web dashboard."""

import json
import re
import tomllib
from pathlib import Path
from typing import Any

REPOSITORY_ROOT = Path(__file__).resolve().parents[3]

CONFIG_PATH = (
    REPOSITORY_ROOT
    / "experiments"
    / "03_ancestral_pangenomes"
    / "configs"
    / "experiment.toml"
)

DASHBOARD_DATA = (
    REPOSITORY_ROOT
    / "dashboards"
    / "public"
    / "data"
    / "experiment-03"
    / "distributions"
)


def load_config(path: Path) -> dict[str, Any]:
    """Load the experiment configuration."""
    with path.open("rb") as config_file:
        return tomllib.load(config_file)


def make_slug(value: str) -> str:
    """Convert an organism name into a filesystem-friendly identifier."""
    slug = re.sub(r"[^a-zA-Z0-9_-]+", "-", value.strip()).strip("-")

    if not slug:
        raise ValueError(f"Cannot create a filename from organism name: {value!r}")

    return slug.lower()


def load_distributions(path: Path) -> dict[str, Any]:
    """Load the complete Experiment 02 distributions JSON."""
    with path.open("r", encoding="utf-8") as json_file:
        return json.load(json_file)


def prepare_result(result: dict[str, Any]) -> dict[str, Any]:
    """Extract the fields needed by the web dashboard."""
    statistics = result["statistics"]

    return {
        "window_size": result["window_size"],
        "number_of_genomes": statistics["number_of_genomes"],
        "pangenome_size": statistics["pangenome_size"],
        "core_size": statistics["core_size"],
        "shell_size": statistics["shell_size"],
        "genes_per_genome": statistics["genes_per_genome"],
    }


def export_distributions(results: list[dict[str, Any]]) -> int:
    """Export one JSON file per organism, containing all window sizes."""
    DASHBOARD_DATA.mkdir(parents=True, exist_ok=True)

    organism_results: dict[str, dict[str, Any]] = {}

    for result in results:
        organism = result["organism"]
        slug = make_slug(organism)
        prepared_result = prepare_result(result)

        if slug not in organism_results:
            organism_results[slug] = {
                "organism": organism,
                "results": [],
            }

        existing_windows = {
            entry["window_size"] for entry in organism_results[slug]["results"]
        }

        window_size = prepared_result["window_size"]

        if window_size in existing_windows:
            raise ValueError(
                f"Duplicate result for {organism}, window size {window_size}."
            )

        organism_results[slug]["results"].append(prepared_result)

    for slug, data in organism_results.items():
        data["results"].sort(key=lambda entry: entry["window_size"])

        output_path = DASHBOARD_DATA / f"{slug}.json"

        with output_path.open("w", encoding="utf-8") as json_file:
            json.dump(data, json_file, indent=4)

    return len(organism_results)


def main() -> None:
    """Prepare Experiment 02 data for the web dashboard."""
    config = load_config(CONFIG_PATH)

    analysis_directory = REPOSITORY_ROOT / config["analysis"]["directory"]
    distributions_path = analysis_directory / "data" / "distributions.json"

    if not distributions_path.is_file():
        raise FileNotFoundError(distributions_path)

    source_data = load_distributions(distributions_path)
    exported = export_distributions(source_data["results"])

    print(f"Exported {exported} organism JSON files.")
    print(f"Dashboard data directory: {DASHBOARD_DATA}")


if __name__ == "__main__":
    main()
