use std::collections::{HashMap, VecDeque};

fn main() {
    aoc2026::run(6, part1, part2);
}

// Summary
// Part 1: rebuild the square grid of lights from the wire list, and find the
//         ID of the light in the middle of the grid

fn part1(input: &str) -> u64 {
    // connections are not directional, so add each wire in both directions
    let mut wires: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input.lines() {
        let (light, others) = line.split_once('-').unwrap();
        let light: u64 = light.parse().unwrap();
        for other in others.split(',') {
            let other: u64 = other.parse().unwrap();
            wires.entry(light).or_default().push(other);
            wires.entry(other).or_default().push(light);
        }
    }

    // a light in a corner has only 2 neighbours
    let corners: Vec<u64> = wires
        .iter()
        .filter(|(_, next)| next.len() == 2)
        .map(|(light, _)| *light)
        .collect();

    // walk from each corner (BFS) and keep the number of steps to each light;
    // the middle light is the only one at the same distance from all 4 corners
    let mut steps: HashMap<u64, Vec<usize>> = HashMap::new();
    for corner in corners {
        let mut seen: HashMap<u64, usize> = HashMap::new();
        let mut queue = VecDeque::new();
        seen.insert(corner, 0);
        queue.push_back(corner);
        while let Some(light) = queue.pop_front() {
            let dist = seen[&light];
            for next in &wires[&light] {
                if !seen.contains_key(next) {
                    seen.insert(*next, dist + 1);
                    queue.push_back(*next);
                }
            }
        }

        for (light, dist) in seen {
            steps.entry(light).or_default().push(dist);
        }
    }

    // find the light where the 4 distances are all the same
    let mut middle = 0;
    for (light, dists) in &steps {
        if dists.iter().all(|d| *d == dists[0]) {
            middle = *light;
        }
    }

    middle
}

fn part2(input: &str) -> String {
    // where lights 1, 2 and 3 must go
    let target1: (i64, i64) = (47, 30);
    let target2: (i64, i64) = (29, 59);
    let target3: (i64, i64) = (56, 35);

    // same wire list as part 1
    let mut wires: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input.lines() {
        let (light, others) = line.split_once('-').unwrap();
        let light: u64 = light.parse().unwrap();
        for other in others.split(',') {
            let other: u64 = other.parse().unwrap();
            wires.entry(light).or_default().push(other);
            wires.entry(other).or_default().push(light);
        }
    }

    // the grid is square, so the side is the square root of the light count
    let side = (wires.len() as f64).sqrt() as usize;

    let corners: Vec<u64> = wires
        .iter()
        .filter(|(_, next)| next.len() == 2)
        .map(|(light, _)| *light)
        .collect();

    // steps from each corner to each light (BFS), one map per corner
    let mut steps: Vec<HashMap<u64, usize>> = Vec::new();
    for corner in &corners {
        let mut seen: HashMap<u64, usize> = HashMap::new();
        let mut queue = VecDeque::new();
        seen.insert(*corner, 0);
        queue.push_back(*corner);
        while let Some(light) = queue.pop_front() {
            let dist = seen[&light];
            for next in &wires[&light] {
                if !seen.contains_key(next) {
                    seen.insert(*next, dist + 1);
                    queue.push_back(*next);
                }
            }
        }
        steps.push(seen);
    }

    // put corner A at row 0, column 0, and a corner B on the same side at
    // row 0, column side - 1 (the opposite corner is 2 * (side - 1) away)
    let a = &steps[0];
    let b = steps
        .iter()
        .find(|seen| seen[&corners[0]] == side - 1)
        .unwrap();

    // from A: steps = row + col; from B: steps = row + (side - 1 - col)
    let mut grid: HashMap<u64, (i64, i64)> = HashMap::new();
    for light in wires.keys() {
        let da = a[light] as i64;
        let db = b[light] as i64;
        let n = side as i64 - 1;
        let row = (da + db - n) / 2;
        let col = (da - db + n) / 2;
        grid.insert(*light, (col, row));
    }

    // Use complex numbers: a position is col + i * row. Turning and scaling
    // the grid is a multiplication by one complex number u, and a flip is
    // the conjugate (row becomes -row). Light 1 is the origin.
    let (c1, r1) = grid[&1];
    let mut answer = String::new();
    for flip in [1, -1] {
        // light 2, seen from light 1, in grid units and on the target
        let (c2, r2) = grid[&2];
        let (zx, zy) = (c2 - c1, flip * (r2 - r1));
        let (tx, ty) = (target2.0 - target1.0, target2.1 - target1.1);

        // u = t / z = t * conj(z) / |z|^2
        let size = zx * zx + zy * zy;
        let ux_top = tx * zx + ty * zy;
        let uy_top = ty * zx - tx * zy;
        if ux_top % size != 0 || uy_top % size != 0 {
            continue;
        }
        let (ux, uy) = (ux_top / size, uy_top / size);

        // check this turn with light 3
        let (c3, r3) = grid[&3];
        let (zx, zy) = (c3 - c1, flip * (r3 - r1));
        let x3 = target1.0 + zx * ux - zy * uy;
        let y3 = target1.1 + zx * uy + zy * ux;
        if (x3, y3) != target3 {
            continue;
        }

        // move light 2026 the same way
        let (c, r) = grid[&2026];
        let (zx, zy) = (c - c1, flip * (r - r1));
        let x = target1.0 + zx * ux - zy * uy;
        let y = target1.1 + zx * uy + zy * ux;
        answer = format!("{x},{y}");
    }

    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    const ANSWER1: u64 = 0;
    const ANSWER2: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(6)), ANSWER1);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(6)), ANSWER2);
    }
}
