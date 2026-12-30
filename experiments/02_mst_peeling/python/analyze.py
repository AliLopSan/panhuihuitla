import tomllib
from pathlib import Path

from analysis_outputs import write_distributions_json, write_summary_csv
from panhuihuitla.analysis.experiment import analyze_mst_peeling_results

EXPERIMENT_DIR = Path(__file__).resolve().parent.parent
CONFIG_PATH = EXPERIMENT_DIR / "configs" / "experiment.toml"


def load_config(config_path: Path) -> dict:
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


def main():
    """Run MST peeling along all adjacencies results."""
    config = load_config(CONFIG_PATH)

    repository_root = EXPERIMENT_DIR.parents[1]

    results_directory = repository_root / config["output"]["directory"]

    analysis_directory = repository_root / config["analysis"]["output_directory"]

    results = analyze_mst_peeling_results(results_directory)

    data_directory = analysis_directory / "data"

    write_summary_csv(
        results,
        data_directory / "summary.csv",
    )

    write_distributions_json(
        results,
        data_directory / "distributions.json",
        config["experiment"],
    )

    print(f"Experiment: {config['experiment']['name']}")
    print(f"Analyzed {len(results)} pangenomes.")
    print(f"Analysis outputs written to: {data_directory}")


if __name__ == "__main__":
    main()
