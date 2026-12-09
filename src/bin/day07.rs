use std::collections::HashMap;

fn main() {
    aoc2026::run(7, part1, part2);
}

// Summary
// Part 1: each location is at fixed coordinates, at an offset from another
//         location, or halfway between two locations; find the SHOVEL
// Part 2: find location X; rules alone do not reach it, so solve all
//         rules together as a system of linear equations

fn part1(input: &str) -> String {
    // keep each line by the name of the location it describes
    let mut rules: HashMap<&str, &str> = HashMap::new();
    for line in input.lines() {
        let (name, rule) = line.split_once(" is ").unwrap();
        rules.insert(name, rule);
    }

    // go over the rules again and again, and fill in each location as soon
    // as the locations it needs are known
    let mut known: HashMap<&str, (i64, i64)> = HashMap::new();
    while !known.contains_key("SHOVEL") {
        let count = known.len();

        for (name, rule) in &rules {
            if known.contains_key(name) {
                continue;
            }

            if let Some(coords) = rule.strip_prefix("at ") {
                // "at 123,456"
                let (x, y) = coords.split_once(',').unwrap();
                known.insert(name, (x.parse().unwrap(), y.parse().unwrap()));
            } else if let Some(pair) = rule.strip_prefix("between ") {
                // "between X and Y"
                let (a, b) = pair.split_once(" and ").unwrap();
                if let (Some(&(ax, ay)), Some(&(bx, by))) = (known.get(a), known.get(b)) {
                    known.insert(name, ((ax + bx) / 2, (ay + by) / 2));
                }
            } else {
                // "-2,+8 from X" (parse accepts the "+" sign)
                let (offset, from) = rule.split_once(" from ").unwrap();
                let (dx, dy) = offset.split_once(',').unwrap();
                let (dx, dy): (i64, i64) = (dx.parse().unwrap(), dy.parse().unwrap());
                if let Some(&(x, y)) = known.get(from) {
                    known.insert(name, (x + dx, y + dy));
                }
            }
        }

        // stop if a full pass found nothing new
        assert!(known.len() > count, "cannot find the SHOVEL");
    }

    let (x, y) = known["SHOVEL"];
    format!("{x},{y}")
}

fn part2(input: &str) -> String {
    // Some names have more than one rule, and some rules point to names that
    // no line defines, so walking the rules like in part 1 never reaches X.
    // Instead, write every rule as a linear equation and solve them all at
    // once (Gauss-Jordan). Each row has one column per name, then the x and
    // y values on the right side (the two axes do not mix).

    // give each name a column number
    let mut column: HashMap<&str, usize> = HashMap::new();
    for word in input.split([' ', ',', '\n']) {
        if !word.is_empty() && word.chars().all(|c| c.is_ascii_uppercase()) {
            let next = column.len();
            column.entry(word).or_insert(next);
        }
    }
    let names = column.len();
    let x_col = names;
    let y_col = names + 1;

    let mut rows: Vec<Vec<f64>> = Vec::new();
    for line in input.lines() {
        let (name, rule) = line.split_once(" is ").unwrap();
        let mut row = vec![0.0; names + 2];
        row[column[name]] = 1.0;

        if let Some(coords) = rule.strip_prefix("at ") {
            // name = (x, y)
            let (x, y) = coords.split_once(',').unwrap();
            row[x_col] = x.parse().unwrap();
            row[y_col] = y.parse().unwrap();
        } else if let Some(pair) = rule.strip_prefix("between ") {
            // name - a/2 - b/2 = 0
            let (a, b) = pair.split_once(" and ").unwrap();
            row[column[a]] -= 0.5;
            row[column[b]] -= 0.5;
        } else {
            // name - from = (dx, dy)
            let (offset, from) = rule.split_once(" from ").unwrap();
            let (dx, dy) = offset.split_once(',').unwrap();
            row[column[from]] -= 1.0;
            row[x_col] = dx.parse().unwrap();
            row[y_col] = dy.parse().unwrap();
        }
        rows.push(row);
    }

    // Gauss-Jordan: for each column, find a row to use as pivot, scale it to
    // 1, and clear that column in all other rows
    let mut pivot_row = 0;
    let mut pivot_of: HashMap<usize, usize> = HashMap::new();
    for col in 0..names {
        // the biggest value keeps the rounding errors small
        let mut best = pivot_row;
        for r in pivot_row..rows.len() {
            if rows[r][col].abs() > rows[best][col].abs() {
                best = r;
            }
        }
        if best >= rows.len() || rows[best][col].abs() < 1e-9 {
            continue;
        }
        rows.swap(pivot_row, best);

        let scale = rows[pivot_row][col];
        for v in rows[pivot_row].iter_mut() {
            *v /= scale;
        }

        let pivot = rows[pivot_row].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            let factor = row[col];
            if r != pivot_row && factor != 0.0 {
                for (v, p) in row.iter_mut().zip(&pivot) {
                    *v -= factor * p;
                }
            }
        }

        pivot_of.insert(col, pivot_row);
        pivot_row += 1;
    }

    // X is known only if its row has no other name left in it
    let row = &rows[pivot_of[&column["X"]]];
    let others = (0..names).filter(|c| row[*c].abs() > 1e-9).count();
    assert_eq!(others, 1, "the rules do not fix X");

    let x = row[x_col].round() as i64;
    let y = row[y_col].round() as i64;
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    const ANSWER1: &str = "";
    const ANSWER2: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(7)), ANSWER1);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(7)), ANSWER2);
    }
}
