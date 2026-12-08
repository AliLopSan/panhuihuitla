"""Generate inference statistics figures."""

import matplotlib.pyplot as plt

from panhuihuitla.visualization.inference_stats import (
    InferenceStatsVisualizer,
)

visualizer = InferenceStatsVisualizer()

data_path = "../results/inference/2026-12-07/tree_3_peeling_summary.csv"

statistics = [
    ("num_genes", "Total number of genes"),
    ("num_core_genes", "Number of core genes"),
    ("num_genomes", "Number of genomes"),
]

for column, title in statistics:
    fig, ax = visualizer.plot_statistic(
        data=data_path,
        column=column,
        title=title,
    )

    fig.savefig(f"../results/plots/2026-12-07/{column}.pdf", bbox_inches="tight")
    plt.show()
    plt.close(fig)