from dataclasses import dataclass


@dataclass
class UnimogGenome:
    gene_ids: set[int]
    path_lengths: tuple[int, ...]


@dataclass
class UnimogPangenome:
    name: str
    window_size: int
    genomes: tuple[UnimogGenome, ...]