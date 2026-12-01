use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Root directory holding puzzle inputs, resolved relative to the crate so it
/// works regardless of the current working directory.
fn inputs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs")
}

/// Path to the real puzzle input for `day`, e.g. `inputs/day01.txt`.
pub fn input_path(day: u8) -> PathBuf {
    inputs_dir().join(format!("day{day:02}.txt"))
}

/// Path to the example input for `day`, e.g. `inputs/examples/day01.txt`.
pub fn example_path(day: u8) -> PathBuf {
    inputs_dir().join("examples").join(format!("day{day:02}.txt"))
}

/// Reads the real puzzle input for `day`, returning an I/O error if missing.
pub fn try_read_input(day: u8) -> io::Result<String> {
    fs::read_to_string(input_path(day))
}

/// Reads the example input for `day`, returning an I/O error if missing.
pub fn try_read_example(day: u8) -> io::Result<String> {
    fs::read_to_string(example_path(day))
}

/// Reads the real puzzle input for `day`. Panics if the file cannot be read.
pub fn read_input(day: u8) -> String {
    try_read_input(day).unwrap_or_else(|e| {
        panic!("failed to read {}: {e}", input_path(day).display())
    })
}

/// Reads the example input for `day`. Panics if the file cannot be read.
pub fn read_example(day: u8) -> String {
    try_read_example(day).unwrap_or_else(|e| {
        panic!("failed to read {}: {e}", example_path(day).display())
    })
}
