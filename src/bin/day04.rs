fn main() {
    aoc2026::run(4, part1, part2);
}

// Summary
// Part 1: for each barcode, find the shortest pattern that repeats to match
//         every known color ("?" matches any color), and add up the lengths
// Part 2: same, but all the lines together are one long barcode

fn part1(input: &str) -> u64 {
    let mut total: u64 = 0;

    for line in input.lines() {
        let barcode: Vec<char> = line.chars().collect();

        // try the shortest pattern first; the full length always fits
        for p in 1..=barcode.len() {
            let mut fits = true;

            // positions start, start + p, start + 2p, ... get the same pattern color
            for start in 0..p {
                let mut known: Option<char> = None;

                for i in (start..barcode.len()).step_by(p) {
                    let c = barcode[i];
                    if c == '?' {
                        continue;
                    }
                    match known {
                        // two different known colors in one group: this p fails
                        Some(k) if k != c => fits = false,
                        _ => known = Some(c),
                    }
                }
            }

            if fits {
                // eprintln!("{line}: {p}");
                total += p as u64;
                break;
            }
        }
    }

    total
}

fn part2(input: &str) -> u64 {
    // the newlines are not part of the barcode
    let barcode: Vec<char> = input.chars().filter(|c| *c != '\n').collect();

    // try the shortest pattern first; the full length always fits
    for p in 1..=barcode.len() {
        let mut fits = true;

        // positions start, start + p, start + 2p, ... get the same pattern color
        for start in 0..p {
            let mut known: Option<char> = None;

            for i in (start..barcode.len()).step_by(p) {
                let c = barcode[i];
                if c == '?' {
                    continue;
                }
                match known {
                    // two different known colors in one group: this p fails
                    Some(k) if k != c => fits = false,
                    _ => known = Some(c),
                }
            }
        }

        if fits {
            return p as u64;
        }
    }

    unreachable!("the full length always fits")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER1: u64 = 8221;
    const ANSWER2: u64 = 1837;

    #[test]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(4)), ANSWER1);
    }

    #[test]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(4)), ANSWER2);
    }
}
