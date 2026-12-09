from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
import seaborn as sns

from panhuihuitla.visualization.base import BaseVisualizer
from panhuihuitla.visualization.inference_stats import InferenceStatsVisualizer


def freedman_diaconis_bins(series: pd.Series, min_bins: int = 5, max_bins: int = 60) -> int:
    """Rule of thumb for calculating optimal number of bins.

    Args:
        series: Pandas series.
        min_bins: Minimum number of bins.
        max_bins: Maximum number of bins.
    """
    values = series.dropna().to_numpy()
    n = len(values)
    if n < 2:
        return min_bins

    q75, q25 = np.percentile(values, [75, 25])
    iqr = q75 - q25
    data_range = values.max() - values.min()

    if iqr > 0 and data_range > 0:
        bin_width = 2 * iqr / (n ** (1 / 3))
        bins = int(np.ceil(data_range / bin_width))
    else:
        # Fallback to Sturges when IQR is 0
        bins = int(np.ceil(np.log2(n) + 1))

    return int(np.clip(bins, min_bins, max_bins))


class AdjacencyStatsVisualizer(BaseVisualizer):
    """Visualizer for adjacency statistics."""

    COLORS = {
        "degree_distribution": "#ed814f",
        "weight_distribution": "#8a7b7b",
    }

    REQUIRED_COLUMNS = {
        "source",
        "target",
        "weight",
    }

    def __init__(
        self,
        title_size: int = 28,
        label_size: int = 25,
        tick_size: int = 20,
    ) -> None:
        """Initilization."""
        super.__init__(title_size, label_size, tick_size)

    @staticmethod
    def _load_data(data: pd.DataFrame | str | Path) -> pd.DataFrame:
        """Load data from DataFrame or CSV file.

        Args:
            data: Input DataFrame or path to CSV file.

        Returns:
            A copy of the input DataFrame.

        Raises:
            ValueError: If required columns are not present in the DataFrame.
        """
        if isinstance(data, pd.DataFrame):
            df = data.copy()
        else:
            df = pd.read_csv(data)

        missing_columns = InferenceStatsVisualizer.REQUIRED_COLUMNS - set(df.columns)

        if missing_columns:
            raise ValueError(f"Missing required columns: {sorted(missing_columns)}")
        return df

    def plot_degree_distribution(
        self,
        data: pd.DataFrame | str | Path,
        title: str,
        figsize: tuple[int, int] = (8, 12),
    ) -> tuple[plt.Figure, plt.Axes]:
        """Create a dist plot for every species.

        Args:
            data: Input Weighted Adjacency csv.
            title: Figure Title.
            figsize: Figure dimensions.

        Returns:
            The Matplotlib figure and axes.
        """
        df = self._load_data(data)

        degrees = (
            pd.concat([df["source"], df["target"]], ignore_index=True)
            .value_counts()
            .rename_axis("node")
            .reset_index(name="degree")
        )

        n_bins = freedman_diaconis_bins(degrees["degree"])

        fig, ax = plt.subplots(figsize=figsize)

        sns.histplot(
            data=degrees,
            x="degree",
            bins=n_bins,
            kde=True,
            color=self.COLORS["degree_distribution"],
            line_kws={"linewidth": 2},
            ax=ax,
        )
        ax[0].set_title(title)
        ax[0].set_xlabel("Degree (k)")
        ax[0].set_ylabel("Number of Nodes")

        fig.tight_layout()

        return fig, ax

    def plot_weight_distribution(
        self,
        data: pd.DataFrame | str | Path,
        title: str,
        figsize: tuple[int, int] = (8, 12),
    ) -> tuple[plt.Figure, plt.Axes]:
        """Create a dist plot for edge weights.

        Args:
            data: Input Weighted Adjacency Graph as csv.
            title: Figure Title.
            figsize: Figure dimensions.

        Returns:
            The Matplotlib figure and axes.
        """
        df = self._load_data(data)

        fig, ax = plt.subplots(figsize=figsize)
        n_bins = freedman_diaconis_bins(df["degree"])

        sns.histplot(
            data=df,
            x="weight",
            bins=n_bins,
            kde=True,
            color=self.COLORS["weight_distribution"],
            line_kws={"linewidth": 2},
            ax=ax,
        )
        ax[0].set_title("Node Degree Distribution")
        ax[0].set_xlabel("Degree (k)")
        ax[0].set_ylabel("Number of Nodes")

        fig.tight_layout()

        return fig, ax
