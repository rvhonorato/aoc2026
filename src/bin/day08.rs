fn main() {
    aoc2026::run(8, part1, part2);
}

// Summary
// Part 1: grow the seed: on step N, copy the N letters that start at
//         letter N to the end, in reverse order; then read the password
// Part 2: same, but the start is 100000000000000 later, so follow each
//         letter back to the seed in place of building the string

fn part1(input: &str) -> String {
    // the three lines are "Seed: ...", "Password start: ..." and
    // "Password length: ..."
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed = values.next().unwrap();
    let start: usize = values.next().unwrap().parse().unwrap();
    let length: usize = values.next().unwrap().parse().unwrap();

    // the start counts from 1, so the last letter we need is at this index
    let end = start - 1 + length;

    let mut letters: Vec<char> = seed.chars().collect();
    let mut step = 1;
    while letters.len() < end {
        // step N takes the N letters from letter N (index N - 1)
        let copy: Vec<char> = letters[step - 1..step - 1 + step].to_vec();
        letters.extend(copy.iter().rev());
        step += 1;
    }

    letters[start - 1..end].iter().collect()
}

fn part2(input: &str) -> String {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed: Vec<char> = values.next().unwrap().chars().collect();
    let start: u64 = values.next().unwrap().parse().unwrap();
    let length: u64 = values.next().unwrap().parse().unwrap();
    let start = start + 100000000000000;

    // The string is now far too long to build. But every letter after the
    // seed is a copy of an earlier letter, so follow each position back
    // until it lands inside the seed.
    let seed_len = seed.len() as u64;
    let mut password = String::new();
    for wanted in start - 1..start - 1 + length {
        let mut pos = wanted;
        while pos >= seed_len {
            // find step n: after step n the string has seed_len + n(n+1)/2
            // letters, so step n wrote the block [before, before + n)
            let mut n = ((2 * (pos - seed_len)) as f64).sqrt() as u64;
            while seed_len + n * (n + 1) / 2 <= pos {
                n += 1;
            }
            while n > 1 && seed_len + (n - 1) * n / 2 > pos {
                n -= 1;
            }
            let before = seed_len + (n - 1) * n / 2;

            // the block is letters n-1 .. 2n-2 in reverse, so offset k in
            // the block is a copy of letter 2n-2-k
            let k = pos - before;
            pos = 2 * n - 2 - k;
        }
        password.push(seed[pos as usize]);
    }

    password
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    const ANSWER1: &str = "";
    const ANSWER2: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(8)), ANSWER1);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(8)), ANSWER2);
    }
}
