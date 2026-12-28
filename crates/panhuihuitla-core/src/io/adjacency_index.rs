use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use crate::datastructures::adjacency_index::EdgeRow;

/// Iterates over the adjacency rows in a CSV file.
///
/// Expected format:
/// source,target,weight
///
/// Lines beginning with '#' are ignored.
pub fn for_each_row<F>(path: impl AsRef<Path>, mut on_row: F) -> io::Result<()>
where
    F: FnMut(EdgeRow),
{
    let path = path.as_ref();

    let file = File::open(path)?;

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .trim(csv::Trim::All)
        .comment(Some(b'#'))
        .from_reader(BufReader::with_capacity(256 * 1024, file));

    // Validate the CSV header.
    let headers = reader
        .headers()
        .map_err(|error| csv_to_io_error(path, error))?;

    if headers.len() != 3
        || headers.get(0) != Some("source")
        || headers.get(1) != Some("target")
        || headers.get(2) != Some("weight")
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Expected CSV header 'source,target,weight' in {}",
                path.display()
            ),
        ));
    }

    // Process the records.
    for result in reader.records() {
        let record = result.map_err(|error| csv_to_io_error(path, error))?;

        let line = record
            .position()
            .map(|position| position.line())
            .unwrap_or(0);

        let source = parse_column(&record, 0, "source", path, line)?;
        let target = parse_column(&record, 1, "target", path, line)?;
        let weight = parse_column(&record, 2, "weight", path, line)?;

        on_row(EdgeRow {
            source,
            target,
            weight,
        });
    }

    Ok(())
}

fn parse_column(
    record: &csv::StringRecord,
    index: usize,
    column: &str,
    path: &Path,
    line: u64,
) -> io::Result<u32> {
    let value = record.get(index).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Missing column '{column}' in {}", path.display()),
        )
    })?;

    value.parse::<u32>().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Invalid value '{value}' for column '{column}' \
                 at line {line} in {}: {error}",
                path.display()
            ),
        )
    })
}

fn csv_to_io_error(path: &Path, error: csv::Error) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("Error reading CSV file {}: {error}", path.display()),
    )
}
