"""Classes for batch experiment analysis."""
from dataclasses import dataclass
from pathlib import Path

from panhuihuitla.analysis.unimog import PangenomeStatistics
from panhuihuitla.analysis.unimog import analyze_pangenome
from panhuihuitla.io.reader import read_unimog_file


@dataclass(frozen=True)
class PangenomeAnalysisResult:
    """A class to encompass pangenome descriptive statistics."""
    organism: str
    window_size: int
    statistics: PangenomeStatistics

def analyze_unimog_file(
    path: str | Path,
) -> PangenomeAnalysisResult:
    """A function to analyze a single file."""
    pangenome = read_unimog_file(path)
    statistics = analyze_pangenome(pangenome)

    return PangenomeAnalysisResult(
        organism=pangenome.name,
        window_size=pangenome.window_size,
        statistics=statistics,
    )
def analyze_mst_peeling_results(
    results_directory: str | Path,
) -> tuple[PangenomeAnalysisResult, ...]:
    """A function for batch file analysis."""
    results_directory = Path(results_directory)

    if not results_directory.is_dir():
        raise FileNotFoundError(
            f"Results directory not found: {results_directory}"
        )

    unimog_files = sorted(
        results_directory.glob("window_*/*_peeled.unimog")
    )

    if not unimog_files:
        raise FileNotFoundError(
            f"No peeled UNIMOG files found in {results_directory}"
        )

    results = []

    for file_path in unimog_files:
        result = analyze_unimog_file(file_path)

        # Verify that the directory and file metadata agree.
        directory_window_size = int(file_path.parent.name.removeprefix("window_"))

        if result.window_size != directory_window_size:
            raise ValueError(
                f"Window size mismatch in {file_path}: "
                f"directory indicates {directory_window_size}, "
                f"but header indicates {result.window_size}."
            )

        results.append(result)

    return tuple(results)
