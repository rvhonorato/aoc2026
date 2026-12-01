use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

/// Prints the answer and the time for each part.
pub fn run<A: Display, B: Display>(
    day: u8,
    part1: impl FnOnce(&str) -> A,
    part2: impl FnOnce(&str) -> B,
) {
    let input = read_input(day);
    report(1, || part1(&input));
    report(2, || part2(&input));
}

/// Reads `inputNN.txt` from the project root.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("input{day:02}.txt"));
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    // Only the end: leading spaces can be part of a grid.
    input.trim_end_matches(['\r', '\n']).to_string()
}

fn report<T: Display>(part: u8, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    let elapsed = start.elapsed();
    println!("part {part}: {answer} ({elapsed:.2?})");
}
