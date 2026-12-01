use std::collections::HashMap;

fn main() {
    aoc2026::run(1, part1, part2);
}

// Summary
// Part 1: find the three IDs that appear most often, and multiply them
// Part 2: find the three IDs that appear least often, and multiply them

/// product of the three most common IDs.
fn part1(input: &str) -> u64 {
    // how many containers have each ID.
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let id = line.parse().unwrap();
        *counts.entry(id).or_default() += 1;
    }

    // id: count
    // eprintln!("{counts:?}");

    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();
    entries.sort_by_key(|p| p.1);
    // eprintln!("{entries:?}");

    // that will sort increasing, reverse to get the highest first
    entries.reverse();

    // multiply
    let (a, _) = entries[0];
    let (b, _) = entries[1];
    let (c, _) = entries[2];

    // answer
    a * b * c
}

/// Product of the three least common IDs.
fn part2(input: &str) -> u64 {
    // how many containers have each ID.
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let id = line.parse().unwrap();
        *counts.entry(id).or_default() += 1;
    }

    // id: count
    // eprintln!("{counts:?}");

    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();
    // that will sort increasing, so the lowest is already first
    entries.sort_by_key(|p| p.1);
    // eprintln!("{entries:?}");

    // multiply
    let (a, _) = entries[0];
    let (b, _) = entries[1];
    let (c, _) = entries[2];

    // answer
    a * b * c
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER1: u64 = 261880080;
    const ANSWER2: u64 = 80366627;

    #[test]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(1)), ANSWER1);
    }

    #[test]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(1)), ANSWER2);
    }
}
