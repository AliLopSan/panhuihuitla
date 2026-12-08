"""Shared configuration for Panhuihuitla visualizations."""

import matplotlib.pyplot as plt
import seaborn as sns


class BaseVisualizer:
    """Configure global plotting typography and style."""

    def __init__(
        self,
        title_size: int = 28,
        label_size: int = 25,
        tick_size: int = 20,
    ) -> None:
        """Initialize Matplotlib and Seaborn plotting preferences.

        Args:
            title_size: Font size for plot titles.
            label_size: Font size for axis labels.
            tick_size: Font size for axis ticks and legends.
        """
        custom_rc = {
            "text.usetex": True,
            "font.family": "serif",
            "text.latex.preamble": r"\usepackage{amsmath}",
            "axes.titlesize": title_size,
            "axes.labelsize": label_size,
            "xtick.labelsize": tick_size,
            "ytick.labelsize": tick_size,
            "legend.fontsize": tick_size,
        }

        sns.set_theme(style="whitegrid", rc=custom_rc)