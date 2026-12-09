use grid::Grid;
use std::mem::swap;

const INPUT: &str = include_str!("../input.txt");

const N: u8 = 0b0001;
const S: u8 = 0b0010;
const E: u8 = 0b0100;
const W: u8 = 0b1000;

const DIRS: [(isize, isize, u8, u8); 4] =
    [(-1, 0, N, S), (0, 1, E, W), (1, 0, S, N), (0, -1, W, E)];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Pipe {
    Vertical,   // |
    Horizontal, // -
    SouthEast,  // F
    SouthWest,  // 7
    NorthEast,  // L
    NorthWest,  // J
}

impl Pipe {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::SouthEast,
        Self::SouthWest,
        Self::NorthEast,
        Self::NorthWest,
    ];

    const fn from_char(c: char) -> Option<Self> {
        match c {
            '|' => Some(Self::Vertical),
            '-' => Some(Self::Horizontal),
            'F' => Some(Self::SouthEast),
            '7' => Some(Self::SouthWest),
            'L' => Some(Self::NorthEast),
            'J' => Some(Self::NorthWest),
            _ => None,
        }
    }

    const fn mask(self) -> u8 {
        match self {
            Self::Vertical => N | S,
            Self::Horizontal => E | W,
            Self::SouthEast => S | E,
            Self::SouthWest => S | W,
            Self::NorthEast => N | E,
            Self::NorthWest => N | W,
        }
    }

    const fn duration(self) -> i64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::SouthEast => 5,
            Self::SouthWest => 7,
            Self::NorthEast => 11,
            Self::NorthWest => 13,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Cell {
    Wall,
    Unknown,
    Trace(Pipe),
}

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Self::Wall,
            '.' => Self::Unknown,
            other => Self::Trace(
                Pipe::from_char(other).unwrap_or_else(|| panic!("unexpected cell char: {other:?}")),
            ),
        }
    }
}

#[derive(Clone)]
struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        if self.size[ra] < self.size[rb] {
            swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
    }

    fn component_size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}

fn parse_input(input: &str) -> Grid<Cell> {
    let lines: Vec<&str> = input.lines().collect();
    let cols = lines[0].len();
    let cells = lines
        .into_iter()
        .flat_map(str::chars)
        .map(Cell::from_char)
        .collect();
    Grid::from_vec(cells, cols)
}

fn total_cost(grid: &Grid<Cell>) -> i64 {
    grid.indexed_iter()
        .filter_map(|((i, j), cell)| match cell {
            Cell::Trace(pipe) => Some((1 + i + j * 1000) as i64 * pipe.duration()),
            _ => None,
        })
        .sum()
}

fn neighbor(
    grid: &Grid<Cell>,
    i: usize,
    j: usize,
    di: isize,
    dj: isize,
) -> Option<(usize, usize, Cell)> {
    let ni = i.checked_add_signed(di)?;
    let nj = j.checked_add_signed(dj)?;
    let &cell = grid.get(ni, nj)?;
    Some((ni, nj, cell))
}

fn constraints(grid: &Grid<Cell>, i: usize, j: usize) -> (u8, u8) {
    let mut must = 0u8;
    let mut cant = 0u8;

    for (di, dj, dir, opp) in DIRS {
        match neighbor(grid, i, j, di, dj) {
            None | Some((_, _, Cell::Wall)) => cant |= dir,
            Some((_, _, Cell::Unknown)) => {}
            Some((_, _, Cell::Trace(pipe))) => {
                if pipe.mask() & opp != 0 {
                    must |= dir;
                } else {
                    cant |= dir;
                }
            }
        }
    }

    (must, cant)
}

fn connect_pipe(dsu: &mut Dsu, cols: usize, i: usize, j: usize, pipe: Pipe) {
    let id = i * cols + j;
    let mask = pipe.mask();
    for (di, dj, dir, _) in DIRS {
        if mask & dir != 0 {
            let ni = i.checked_add_signed(di).unwrap();
            let nj = j.checked_add_signed(dj).unwrap();
            dsu.union(id, ni * cols + nj);
        }
    }
}

fn valid_pipes(
    grid: &Grid<Cell>,
    i: usize,
    j: usize,
    mut loop_check: Option<(&mut Dsu, usize)>,
) -> Vec<Pipe> {
    let cols = grid.cols();
    let (must, cant) = constraints(grid, i, j);

    Pipe::ALL
        .into_iter()
        .filter(|&pipe| {
            let m = pipe.mask();
            if (m & must != must) || (m & cant != 0) {
                return false;
            }

            let Some((ref mut dsu, total_pipes)) = loop_check else {
                return true;
            };

            let new_dirs = m & !must;
            let mut roots = vec![dsu.find(i * cols + j)];
            let mut closes_loop = false;

            for (di, dj, dir, _) in DIRS {
                if new_dirs & dir != 0 {
                    let Some((ni, nj, _)) = neighbor(grid, i, j, di, dj) else {
                        return false;
                    };
                    let nroot = dsu.find(ni * cols + nj);
                    if roots.contains(&nroot) {
                        closes_loop = true;
                    } else {
                        roots.push(nroot);
                    }
                }
            }

            if closes_loop {
                let combined_size: usize = roots.into_iter().map(|r| dsu.component_size(r)).sum();
                combined_size == total_pipes
            } else {
                true
            }
        })
        .collect()
}

fn propagate(grid: &mut Grid<Cell>, mut loop_check: Option<(&mut Dsu, usize)>) -> bool {
    let cols = grid.cols();
    let mut changed = true;

    while changed {
        changed = false;
        for i in 0..grid.rows() {
            for j in 0..grid.cols() {
                if grid[(i, j)] != Cell::Unknown {
                    continue;
                }

                let pipes = valid_pipes(
                    grid,
                    i,
                    j,
                    loop_check.as_mut().map(|(dsu, total)| (&mut **dsu, *total)),
                );
                match pipes.as_slice() {
                    [] => return false,
                    [only] => {
                        grid[(i, j)] = Cell::Trace(*only);
                        if let Some((dsu, _)) = loop_check.as_mut() {
                            connect_pipe(dsu, cols, i, j, *only);
                        }
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
    }

    true
}

fn part1(input: &str) -> i64 {
    let mut grid = parse_input(input);
    propagate(&mut grid, None);
    total_cost(&grid)
}

fn part2(input: &str) -> i64 {
    let grid = parse_input(input);
    let cols = grid.cols();
    let total_pipes = grid.iter().filter(|&&cell| cell != Cell::Wall).count();

    let mut dsu = Dsu::new(grid.rows() * cols);
    for ((i, j), &cell) in grid.indexed_iter() {
        if let Cell::Trace(pipe) = cell {
            connect_pipe(&mut dsu, cols, i, j, pipe);
        }
    }

    let mut stack = vec![(grid, dsu)];

    while let Some((mut grid, mut dsu)) = stack.pop() {
        if !propagate(&mut grid, Some((&mut dsu, total_pipes))) {
            continue;
        }

        let mut best: Option<(usize, usize, Vec<Pipe>)> = None;
        for i in 0..grid.rows() {
            for j in 0..grid.cols() {
                if grid[(i, j)] == Cell::Unknown {
                    let pipes = valid_pipes(&grid, i, j, Some((&mut dsu, total_pipes)));
                    if best.as_ref().is_none_or(|b| pipes.len() < b.2.len()) {
                        best = Some((i, j, pipes));
                    }
                }
            }
        }

        match best {
            None => return total_cost(&grid),
            Some((i, j, pipes)) => {
                for pipe in pipes {
                    let mut next_grid = grid.clone();
                    let mut next_dsu = dsu.clone();
                    next_grid[(i, j)] = Cell::Trace(pipe);
                    connect_pipe(&mut next_dsu, cols, i, j, pipe);
                    stack.push((next_grid, next_dsu));
                }
            }
        }
    }

    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 290521);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 662985);
    }
}
