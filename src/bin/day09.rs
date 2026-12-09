fn main() {
    aoc2026::run(9, part1, part2);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    V, // vertical
    H, // horizontal
    F,
    S, // 7
    L,
    J, // J
}

impl Shape {
    const ALL: [Shape; 6] = [Shape::V, Shape::H, Shape::F, Shape::S, Shape::L, Shape::J];
    fn from_char(c: char) -> Option<Shape> {
        match c {
            '|' => Some(Shape::V),
            '-' => Some(Shape::H),
            'F' => Some(Shape::F),
            '7' => Some(Shape::S),
            'L' => Some(Shape::L),
            'J' => Some(Shape::J),
            _ => None,
        }
    }

    fn connects(&self, dir: Direction) -> bool {
        matches!(
            (self, dir),
            (Shape::V, Direction::Up | Direction::Down)
                | (Shape::H, Direction::Left | Direction::Right)
                | (Shape::F, Direction::Down | Direction::Right)
                | (Shape::S, Direction::Down | Direction::Left)
                | (Shape::L, Direction::Up | Direction::Right)
                | (Shape::J, Direction::Up | Direction::Left)
        )
    }

    fn base_time(&self) -> u64 {
        match self {
            Shape::V => 2,
            Shape::H => 3,
            Shape::F => 5,
            Shape::S => 7,
            Shape::L => 11,
            Shape::J => 13,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tile {
    Wall,
    Damaged,
    Trace(Shape),
}

impl Tile {
    // box-drawing chars show the lines better than the puzzle chars
    fn to_char(self) -> char {
        match self {
            Tile::Wall => '█',
            Tile::Damaged => '·',
            Tile::Trace(Shape::V) => '│',
            Tile::Trace(Shape::H) => '─',
            Tile::Trace(Shape::F) => '┌',
            Tile::Trace(Shape::S) => '┐',
            Tile::Trace(Shape::L) => '└',
            Tile::Trace(Shape::J) => '┘',
        }
    }
}

#[derive(Clone, Debug)]
struct Board {
    tiles: Vec<Vec<Tile>>,
    height: usize,
    width: usize,
}

impl Board {
    fn parse(input: &str) -> Board {
        let mut tiles: Vec<Vec<Tile>> = Vec::new();

        for row in input.lines() {
            let mut v: Vec<Tile> = Vec::new();
            for c in row.chars() {
                let t = match c {
                    '#' => Tile::Wall,
                    '.' => Tile::Damaged,
                    other => Tile::Trace(Shape::from_char(other).unwrap()),
                };
                v.push(t);
            }
            tiles.push(v);
        }

        // Assume its squared
        let height = tiles.len();
        let width = tiles[0].len();

        Board {
            tiles,
            height,
            width,
        }
    }

    fn total_time(&self) -> u64 {
        let mut total: u64 = 0;

        for (row, line) in self.tiles.iter().enumerate() {
            for (col, tile) in line.iter().enumerate() {
                if let Tile::Trace(shape) = tile {
                    // From the problem description the actual print time depends on the position
                    let factor = 1 + row as u64 + 1000 * col as u64;
                    total += shape.base_time() * factor
                }
            }
        }
        total
    }

    // stderr, so the animation does not mix with the answer on stdout.
    // Colours: grey = input, green = found earlier, yellow = found this pass.
    fn print(&self, start: &[Vec<Tile>], before_pass: &[Vec<Tile>]) {
        for row in 0..self.height {
            let mut text = String::new();
            for col in 0..self.width {
                let tile = self.tiles[row][col];
                let colour = if tile != before_pass[row][col] {
                    "\x1b[1;33m"
                } else if tile != start[row][col] {
                    "\x1b[32m"
                } else {
                    "\x1b[90m"
                };
                text.push_str(colour);
                text.push(tile.to_char());
            }
            // reset the colour at the end of the line
            eprintln!("{text}\x1b[0m");
        }
    }

    fn solve_part1(&mut self) {
        // run with LIVE=1 to watch each pass
        let live = std::env::var("LIVE").is_ok();
        let mut pass = 0;

        let mut changed = true;

        // keep going until the board is solved
        // copies of the board, to colour the tiles that each pass finds
        let start = self.tiles.clone();
        while changed {
            changed = false;
            let before_pass = self.tiles.clone();
            for row in 0..self.height {
                for col in 0..self.width {
                    let tile = self.tiles[row][col];
                    if tile != Tile::Damaged {
                        // We only fix the damaged ones so if its not it can be skipped
                        continue;
                    }

                    // solve!
                    // so in this position, which of the shapes could be here?
                    let mut fitting: Vec<Shape> = Vec::new();
                    for shape in Shape::ALL {
                        let mut fits = true;
                        // in all directions
                        for dir in Direction::ALL {
                            // see who the neighbour is
                            let neighbour = self.neighbour(row, col, dir);

                            // does it connect in this direction?
                            let shape_connects = shape.connects(dir);

                            // does the neighbour have a line to this edge?
                            let neighbour_connects = match neighbour {
                                // nothing ever crosses into a wall or off the board
                                None | Some(Tile::Wall) => false,
                                Some(Tile::Trace(other)) => other.connects(dir.opposite()),
                                // not decided yet, so it can still agree with anything
                                Some(Tile::Damaged) => continue,
                            };

                            // both sides of the edge must agree
                            if shape_connects != neighbour_connects {
                                fits = false;
                            }
                        }
                        if fits {
                            fitting.push(shape)
                        }
                    }
                    // only one thing fits here, set it
                    if fitting.len() == 1 {
                        self.tiles[row][col] = Tile::Trace(fitting[0]);
                        changed = true
                    }
                }
            }

            if live {
                pass += 1;
                // clear the screen and move the cursor to the top left
                eprint!("\x1b[2J\x1b[H");
                eprintln!("pass {pass}");
                self.print(&start, &before_pass);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    }

    fn solve_part2(&self) -> Option<Board> {
        // run with LIVE=1 to watch each step of the search
        let live = std::env::var("LIVE").is_ok();
        let start = self.tiles.clone();
        let mut step = 0;
        self.search(&start, live, &mut step)
    }

    // Part 2: deduce what is certain, then guess a shape for one damaged
    // tile and search on from there. A wrong guess ends in a dead end, and
    // then we try the next shape. `start` is the input board, for the colours.
    fn search(&self, start: &[Vec<Tile>], live: bool, step: &mut usize) -> Option<Board> {
        let mut board = self.clone();
        if !board.deduce_part2() {
            return None;
        }

        if live {
            *step += 1;
            // clear the screen and move the cursor to the top left
            eprint!("\x1b[2J\x1b[H");
            eprintln!("step {step}");
            board.print(start, &self.tiles);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        // guess where the fewest shapes fit, so each guess is most likely right
        let mut best: Option<(usize, usize, Vec<Shape>)> = None;
        for row in 0..board.height {
            for col in 0..board.width {
                if board.tiles[row][col] != Tile::Damaged {
                    continue;
                }
                let fitting = board.fitting_part2(row, col);
                let better = match &best {
                    None => true,
                    Some((_, _, best_fitting)) => fitting.len() < best_fitting.len(),
                };
                if better {
                    best = Some((row, col, fitting));
                }
            }
        }

        // no damaged tile left, so the loop is complete
        let Some((row, col, fitting)) = best else {
            return Some(board);
        };

        for shape in fitting {
            let mut guess = board.clone();
            guess.tiles[row][col] = Tile::Trace(shape);
            if let Some(solved) = guess.search(start, live, step) {
                return Some(solved);
            }
        }
        None
    }

    // Like solve_part1, but with the part 2 rules. Returns false when a
    // damaged tile has no shape left: an earlier guess was wrong.
    fn deduce_part2(&mut self) -> bool {
        let mut changed = true;
        while changed {
            changed = false;
            for row in 0..self.height {
                for col in 0..self.width {
                    if self.tiles[row][col] != Tile::Damaged {
                        continue;
                    }
                    let fitting = self.fitting_part2(row, col);
                    if fitting.is_empty() {
                        return false;
                    }
                    if fitting.len() == 1 {
                        self.tiles[row][col] = Tile::Trace(fitting[0]);
                        changed = true;
                    }
                }
            }
        }
        true
    }

    // The shapes that can go on a damaged tile with the part 2 rules.
    fn fitting_part2(&self, row: usize, col: usize) -> Vec<Shape> {
        let mut fitting = Vec::new();
        for shape in Shape::ALL {
            let mut fits = true;

            // the same edge check as in part 1
            for dir in Direction::ALL {
                let shape_connects = shape.connects(dir);
                let neighbour_connects = match self.neighbour(row, col, dir) {
                    None | Some(Tile::Wall) => false,
                    Some(Tile::Trace(other)) => other.connects(dir.opposite()),
                    Some(Tile::Damaged) => continue,
                };
                if shape_connects != neighbour_connects {
                    fits = false;
                }
            }

            // a loop may only close on the last damaged tile, so that it is
            // the one big loop and not a small one
            if fits && self.closes_loop(row, col, shape) {
                let damaged = self
                    .tiles
                    .iter()
                    .flatten()
                    .filter(|tile| **tile == Tile::Damaged)
                    .count();
                if damaged > 1 {
                    fits = false;
                }
            }

            if fits {
                fitting.push(shape);
            }
        }
        fitting
    }

    // Walk along the trace that leaves this tile on one line of the shape.
    // If the walk comes back to the tile, the shape closes a loop.
    fn closes_loop(&self, start_row: usize, start_col: usize, shape: Shape) -> bool {
        let mut dir = Direction::ALL
            .into_iter()
            .find(|dir| shape.connects(*dir))
            .unwrap();
        let mut row = start_row;
        let mut col = start_col;

        loop {
            let Some((next_row, next_col)) = self.next_position(row, col, dir) else {
                return false;
            };
            if (next_row, next_col) == (start_row, start_col) {
                return true;
            }
            // the walk stops at a damaged tile or a wall: no loop yet
            let Tile::Trace(next) = self.tiles[next_row][next_col] else {
                return false;
            };
            let came_from = dir.opposite();
            if !next.connects(came_from) {
                return false;
            }
            // leave the next tile on its other line
            dir = Direction::ALL
                .into_iter()
                .find(|dir| *dir != came_from && next.connects(*dir))
                .unwrap();
            row = next_row;
            col = next_col;
        }
    }

    // Like neighbour, but gives the position, which closes_loop needs.
    fn next_position(&self, row: usize, col: usize, dir: Direction) -> Option<(usize, usize)> {
        match dir {
            Direction::Up if row > 0 => Some((row - 1, col)),
            Direction::Down if row + 1 < self.height => Some((row + 1, col)),
            Direction::Left if col > 0 => Some((row, col - 1)),
            Direction::Right if col + 1 < self.width => Some((row, col + 1)),
            _ => None,
        }
    }

    fn neighbour(&self, row: usize, col: usize, dir: Direction) -> Option<Tile> {
        match dir {
            Direction::Up => {
                if row > 0 {
                    // -1 to look in the row above
                    Some(self.tiles[row - 1][col])
                } else {
                    None
                }
            }
            Direction::Down => {
                if row + 1 < self.height {
                    // +1 to look in the row below
                    Some(self.tiles[row + 1][col])
                } else {
                    None
                }
            }
            Direction::Left => {
                if col > 0 {
                    // -1 to look to the left
                    Some(self.tiles[row][col - 1])
                } else {
                    None
                }
            }
            Direction::Right => {
                if col + 1 < self.width {
                    // +1 to look to the right
                    Some(self.tiles[row][col + 1])
                } else {
                    None
                }
            }
        }
    }
}

fn part1(input: &str) -> u64 {
    let mut board = Board::parse(input);
    board.solve_part1();
    board.total_time()
}

fn part2(input: &str) -> u64 {
    let board = Board::parse(input);
    let solved = board.solve_part2().unwrap();
    solved.total_time()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_SMALL: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE1: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), 1853455)
    }

    #[test]
    fn part1_example_small() {
        assert_eq!(part1(EXAMPLE_SMALL), 290521);
    }

    #[test]
    fn part2_example_small() {
        assert_eq!(part2(EXAMPLE_SMALL), 662985);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE1), 2663193);
    }

    const ANSWER1: u64 = 8023509727;
    const ANSWER2: u64 = 8776825166;

    #[test]
    fn part1_answer() {
        assert_eq!(part1(&aoc2026::read_input(9)), ANSWER1);
    }

    #[test]
    fn part2_answer() {
        assert_eq!(part2(&aoc2026::read_input(9)), ANSWER2);
    }
}
