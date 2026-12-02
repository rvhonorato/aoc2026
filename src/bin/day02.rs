use std::collections::HashMap;

fn main() {
    aoc2026::run(2, part1, part2);
}

// Summary
// Part 1: move forward to the next waypoint of each color in the program
//         (pattern "roygbv", start on red), and add up the distances
// Part 2: same rules, but reorder the program: at each step, use the
//         remaining color that moves the robot the farthest

fn part1(input: &str) -> u64 {
    // input = "roygbv";
    // input = "vbgyor";
    // input = "vvvvvv";
    let len = input.len() * 6 + 1;
    let track: Vec<char> = "roygbv".chars().cycle().take(len).collect();
    let mut pos = 0;
    let mut total: u64 = 0;

    // each char is one instruction
    for c in input.chars() {
        // skip the current waypoint: the robot must always move
        // (this matters when the instruction is the same color as the current waypoint)
        let mut next = pos + 1;
        // walk forward on the track until the waypoint has the color we want
        while track[next] != c {
            next += 1
        }

        // add the distance
        total += (next - pos) as u64;

        // the robot is now on that waypoint
        pos = next
    }

    total
}

fn part2(input: &str) -> u64 {
    // input = "rybryb";
    // input = "vbgyor";
    // input = "vvvvvv";

    // now we count how many of each instruction we have, then loop as long
    // as there are instructions; inside the loop we are in a given position,
    // so we look ahead in the track, from 6 steps down to 1, and move to the
    // first waypoint whose color is still in the bag (the farthest possible move)

    // each move is at most 6, so this track is long enough
    let len = input.len() * 6 + 1;
    let track: Vec<char> = "roygbv".chars().cycle().take(len).collect();

    // the order of the program does not matter now, only how many of each color
    let mut bag: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        *bag.entry(c).or_default() += 1;
    }

    let mut pos = 0;
    let mut total: u64 = 0;
    // one move for each letter, but the order comes from the bag, not the input
    for _ in 0..input.len() {
        // the color we pick for this move, and how far it takes the robot
        let mut best = ' ';
        let mut dist = 0;
        // try to do a long move: the waypoint d steps ahead is track[pos + d],
        // so the first color from 6 down to 1 that is still in the bag is the best
        for d in (1..=6).rev() {
            let color = track[pos + d];
            if bag.get(&color).copied().unwrap_or(0) > 0 {
                best = color;
                dist = d;
                break;
            }
        }

        // use up that letter, and move the robot to its waypoint
        //  find this entry and remove one from it;
        // before: {'r': 2, 'y': 2, 'b': 2} / best = b
        //  after: {'r': 2, 'y': 2, 'b': 1}
        *bag.get_mut(&best).unwrap() -= 1;
        total += dist as u64;
        pos += dist;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER1: u64 = 3485;
    const ANSWER2: u64 = 6013;

    #[test]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(2)), ANSWER1);
    }

    #[test]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(2)), ANSWER2);
    }
}
