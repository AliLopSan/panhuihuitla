from dataclasses import dataclass


@dataclass
class UnimogGenome:
    """A simple dataclass for genomes."""

    genome_id: str
    gene_ids: set[int]
    path_lengths: tuple[int, ...]


@dataclass
class UnimogPangenome:
    """A simple pangenome dataclass for pangenomes."""

    name: str
    window_size: int
    genomes: tuple[UnimogGenome, ...]
