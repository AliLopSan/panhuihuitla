"""Tests for UNIMOG file writing."""

from pathlib import Path

import pytest

from panhuihuitla.io.writer import write_filtered_unimog_file


def test_write_filtered_unimog_file_preserves_selected_records(
    tmp_path: Path,
) -> None:
    """Only selected records are copied, in their original order."""
    input_path = tmp_path / "input.unimog"
    output_path = tmp_path / "filtered.unimog"

    first_record = ">acorus_window_2_0\n1 2 3 $\n4 5 |\n"
    second_record = ">acorus_window_2_1\n6 7 8 $\n9 10 |\n"
    third_record = ">acorus_window_2_2\n11 12 13 $\n14 15 |\n"

    input_path.write_text(
        first_record + second_record + third_record,
        encoding="utf-8",
    )

    write_filtered_unimog_file(
        input_path=input_path,
        output_path=output_path,
        retained_genome_ids={
            "acorus_window_2_0",
            "acorus_window_2_2",
        },
    )

    assert output_path.read_text(encoding="utf-8") == (first_record + third_record)


def test_write_filtered_unimog_file_rejects_missing_ids(
    tmp_path: Path,
) -> None:
    """Missing requested identifiers raise without replacing the output."""
    input_path = tmp_path / "input.unimog"
    output_path = tmp_path / "filtered.unimog"

    input_path.write_text(
        ">genome_0\n1 2 |\n",
        encoding="utf-8",
    )
    output_path.write_text(
        "Existing output\n",
        encoding="utf-8",
    )

    with pytest.raises(ValueError, match="genome_1"):
        write_filtered_unimog_file(
            input_path,
            output_path,
            {"genome_1"},
        )

    assert output_path.read_text(encoding="utf-8") == "Existing output\n"


def test_write_filtered_unimog_file_rejects_duplicate_ids(
    tmp_path: Path,
) -> None:
    """Duplicate genome identifiers in the input are rejected."""
    input_path = tmp_path / "input.unimog"
    output_path = tmp_path / "filtered.unimog"

    input_path.write_text(
        ">genome_0\n1 2 |\n>genome_0\n3 4 |\n",
        encoding="utf-8",
    )

    with pytest.raises(ValueError, match="Duplicate genome identifier"):
        write_filtered_unimog_file(
            input_path,
            output_path,
            {"genome_0"},
        )

    assert not output_path.exists()


def test_write_filtered_unimog_file_rejects_same_input_and_output(
    tmp_path: Path,
) -> None:
    """The writer must not overwrite its source file."""
    input_path = tmp_path / "input.unimog"
    input_path.write_text(">genome_0\n1 2 |\n", encoding="utf-8")

    with pytest.raises(ValueError, match="must be different"):
        write_filtered_unimog_file(
            input_path,
            input_path,
            {"genome_0"},
        )

    assert input_path.read_text(encoding="utf-8") == (">genome_0\n1 2 |\n")
