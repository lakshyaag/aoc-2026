use grid::Grid;
use std::collections::{HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

type Pos = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Robot,
    Shelter,
    Crystal,
    Path,
}

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            '@' => Self::Robot,
            'S' => Self::Shelter,
            '#' => Self::Crystal,
            '.' => Self::Path,
            _ => panic!("unexpected character: {c}"),
        }
    }

    fn is_walkable(self) -> bool {
        !matches!(self, Self::Crystal)
    }
}

#[derive(Debug)]
struct Region {
    grid: Grid<Cell>,
}

impl Region {
    fn parse(input: &str) -> Self {
        let rows: Vec<Vec<Cell>> = input
            .lines()
            .map(|line| line.chars().map(Cell::from_char).collect())
            .collect();
        Self {
            grid: Grid::from(rows),
        }
    }

    fn cell(&self, (r, c): Pos) -> Option<Cell> {
        self.grid.get(r, c).copied()
    }

    fn positions_of(&self, target: Cell) -> Vec<Pos> {
        self.grid
            .indexed_iter()
            .filter_map(|(pos, &cell)| (cell == target).then_some(pos))
            .collect()
    }

    fn walkable_neighbors(&self, (r, c): Pos) -> Vec<Pos> {
        const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        DIRS.into_iter()
            .filter_map(|(dr, dc)| {
                let nr = r.checked_add_signed(dr)?;
                let nc = c.checked_add_signed(dc)?;
                self.cell((nr, nc))?.is_walkable().then_some((nr, nc))
            })
            .collect()
    }

    fn min_steps_to_shelter(&self, start: Pos) -> Option<i64> {
        let mut queue: VecDeque<(Pos, i64)> = VecDeque::from([(start, 0)]);
        let mut visited = HashSet::from([start]);

        while let Some((pos, steps)) = queue.pop_front() {
            if self.cell(pos) == Some(Cell::Shelter) {
                return Some(steps);
            }

            for next in self.walkable_neighbors(pos) {
                if visited.insert(next) {
                    queue.push_back((next, steps + 1));
                }
            }
        }

        None
    }

    fn min_total_steps(&self) -> i64 {
        self.positions_of(Cell::Robot)
            .into_iter()
            .map(|robot| {
                self.min_steps_to_shelter(robot)
                    .expect("robot has no path to a shelter")
            })
            .sum()
    }
}

fn parse_regions(input: &str) -> Vec<Region> {
    input.trim().split("\n\n").map(Region::parse).collect()
}

fn part1(input: &str) -> i64 {
    parse_regions(input)
        .iter()
        .map(Region::min_total_steps)
        .product()
}

fn part2(_input: &str) -> i64 {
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
        assert_eq!(part1(SAMPLE), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 11424);
    }
}
