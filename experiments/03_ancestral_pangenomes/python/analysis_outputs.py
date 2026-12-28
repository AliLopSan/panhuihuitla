import csv
import json
from dataclasses import asdict
from pathlib import Path

from panhuihuitla.analysis.experiment import PangenomeAnalysisResult


def write_summary_csv(
    results: tuple[PangenomeAnalysisResult, ...],
    output_path: Path,
) -> None:
    """Write scalar pangenome statistics to a CSV file."""

    output_path.parent.mkdir(parents=True, exist_ok=True)

    fieldnames = [
        "organism",
        "window_size",
        "number_of_genomes",
        "pangenome_size",
        "core_size",
        "shell_size",
    ]

    with output_path.open("w", newline="", encoding="utf-8") as csv_file:
        writer = csv.DictWriter(csv_file, fieldnames=fieldnames)
        writer.writeheader()

        for result in results:
            stats = result.statistics

            writer.writerow(
                {
                    "organism": result.organism,
                    "window_size": result.window_size,
                    "number_of_genomes": stats.number_of_genomes,
                    "pangenome_size": stats.pangenome_size,
                    "core_size": stats.core_size,
                    "shell_size": stats.shell_size,
                }
            )


def write_distributions_json(
    results: tuple[PangenomeAnalysisResult, ...],
    output_path: Path,
    experiment_metadata: dict,
) -> None:
    """Write detailed pangenome distributions to a JSON file."""

    output_path.parent.mkdir(parents=True, exist_ok=True)

    data = {
        "experiment": experiment_metadata,
        "results": [
            {
                "organism": result.organism,
                "window_size": result.window_size,
                "statistics": asdict(result.statistics),
            }
            for result in results
        ],
    }

    with output_path.open("w", encoding="utf-8") as json_file:
        json.dump(data, json_file, indent=4)
