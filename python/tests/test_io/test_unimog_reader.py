
import pytest

from panhuihuitla.io import UnimogFormatError
from panhuihuitla.io import read_unimog_file


def test_read_unimog_file(tmp_path):
    """Read a file containing multiple genome records."""
    content = """>pisbiribito_window_2_0
1 -2 2 | 3 4
5 | -6
>pisbiribito_window_2_1
2 3 | 4 7
"""

    file_path = tmp_path / "test.unimog"
    file_path.write_text(content, encoding="utf-8")

    pangenome = read_unimog_file(file_path)

    assert pangenome.name == "pisbiribito"
    assert pangenome.window_size == 2
    assert len(pangenome.genomes) == 2

    # Gene identifiers are counted by absolute value.
    assert pangenome.genomes[0].gene_ids == {1, 2, 3, 4, 5, 6}


    assert pangenome.genomes[1].gene_ids == {2, 3, 4, 7}

    # Path lengths count entries, including repeated genes.
    assert pangenome.genomes[0].path_lengths == (3, 3, 1)
    assert pangenome.genomes[1].path_lengths == (2, 2)


def test_read_unimog_file_with_underscores_in_organism_name(tmp_path):
    """Are we able to find otro fulano?."""
    content = """>otro_fulano_window_3_0
1 2 3 | 4 5
"""

    file_path = tmp_path / "test.unimog"
    file_path.write_text(content, encoding="utf-8")

    pangenome = read_unimog_file(file_path)

    assert pangenome.name == "otro_fulano"
    assert pangenome.window_size == 3


def test_read_unimog_file_rejects_invalid_header(tmp_path):
    """What happens when the header is not right?."""
    content = """>invalid_header
1 2 3
"""

    file_path = tmp_path / "invalid.unimog"
    file_path.write_text(content, encoding="utf-8")

    with pytest.raises(UnimogFormatError):
        read_unimog_file(file_path)


def test_read_unimog_file_rejects_empty_path(tmp_path):
    """What happens if there is an empty path?."""
    content = """>organism_window_2_0
1 2 || 3 4
"""

    file_path = tmp_path / "empty_path.unimog"
    file_path.write_text(content, encoding="utf-8")

    with pytest.raises(UnimogFormatError):
        read_unimog_file(file_path)


def test_read_unimog_file_rejects_content_before_header(tmp_path):
    """What happens if there is no header?."""
    content = """1 2 3
>organism_window_2_0
4 5
"""

    file_path = tmp_path / "missing_header.unimog"
    file_path.write_text(content, encoding="utf-8")

    with pytest.raises(UnimogFormatError):
        read_unimog_file(file_path)


def test_read_unimog_file_rejects_inconsistent_organisms(tmp_path):
    """What happens if there are inconsistent organisms?."""
    content = """>organism_a_window_2_0
1 2 3
>organism_b_window_2_1
4 5 6
"""

    file_path = tmp_path / "inconsistent.unimog"
    file_path.write_text(content, encoding="utf-8")

    with pytest.raises(UnimogFormatError):
        read_unimog_file(file_path)
