use std::collections::HashSet;

fn main() {
    aoc2026::run(5, part1, part2);
}

// Summary
// Part 1: start at 0, press up to three buttons in every possible way, and add up
//         every distinct number you can reach
// Part 2: same, but press any number of times; a press that gives more than
//         four digits does nothing

// u128: three presses of a long [A] or a big [*A] can go past u64
fn part1(input: &str) -> u128 {
    // "[9] [*9] [1->9]" becomes "9", "*9", "1->9"
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|b| b.trim_start_matches('[').trim_end_matches(']'))
        .collect();

    let mut reached: HashSet<u128> = HashSet::from([0]);
    // the numbers we got with the last press, to press more buttons on
    let mut current: Vec<u128> = vec![0];

    for _press in 0..3 {
        let mut next: Vec<u128> = Vec::new();

        for &value in &current {
            for &button in &buttons {
                let new_value: u128 = if button == "oct" {
                    // the octal digits, read again as a normal number
                    format!("{value:o}").parse().unwrap()
                } else if button == "bksp" {
                    // one digit gives 0, the same as the screen
                    value / 10
                } else if let Some(a) = button.strip_prefix('*') {
                    value * a.parse::<u128>().unwrap()
                } else if let Some(a) = button.strip_prefix('/') {
                    value / a.parse::<u128>().unwrap()
                } else if let Some((a, b)) = button.split_once("->") {
                    value.to_string().replace(a, b).parse().unwrap()
                } else if value == 0 {
                    // [A] on 0 replaces it, so no "09"
                    button.parse().unwrap()
                } else {
                    format!("{value}{button}").parse().unwrap()
                };

                // a number we already have was reached with fewer presses,
                // so its next presses are already in the search
                if reached.insert(new_value) {
                    // eprintln!("{value} [{button}] -> {new_value}");
                    next.push(new_value);
                }
            }
        }

        current = next;
    }

    reached.iter().sum()
}

fn part2(input: &str) -> u128 {
    // "[9] [*9] [1->9]" becomes "9", "*9", "1->9"
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|b| b.trim_start_matches('[').trim_end_matches(']'))
        .collect();

    let mut reached: HashSet<u128> = HashSet::from([0]);
    // the numbers we got with the last press, to press more buttons on
    let mut current: Vec<u128> = vec![0];

    // stop when a round of presses finds no new number
    while !current.is_empty() {
        let mut next: Vec<u128> = Vec::new();

        for &value in &current {
            for &button in &buttons {
                let new_value: u128 = if button == "oct" {
                    // the octal digits, read again as a normal number
                    format!("{value:o}").parse().unwrap()
                } else if button == "bksp" {
                    // one digit gives 0, the same as the screen
                    value / 10
                } else if let Some(a) = button.strip_prefix('*') {
                    value * a.parse::<u128>().unwrap()
                } else if let Some(a) = button.strip_prefix('/') {
                    value / a.parse::<u128>().unwrap()
                } else if let Some((a, b)) = button.split_once("->") {
                    value.to_string().replace(a, b).parse().unwrap()
                } else if value == 0 {
                    // [A] on 0 replaces it, so no "09"
                    button.parse().unwrap()
                } else {
                    format!("{value}{button}").parse().unwrap()
                };

                // more than four digits: the button does nothing, and the
                // screen keeps a value we already have
                if new_value > 9999 {
                    continue;
                }

                if reached.insert(new_value) {
                    // eprintln!("{value} [{button}] -> {new_value}");
                    next.push(new_value);
                }
            }
        }

        current = next;
    }

    reached.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER1: u128 = 0;
    const ANSWER2: u128 = 0;

    #[test]
    #[ignore = "not solved yet"]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(5)), ANSWER1);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(5)), ANSWER2);
    }
}
