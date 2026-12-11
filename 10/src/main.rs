use grid::Grid;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

type Pos = (usize, usize);
type Dir = (isize, isize);
const DIRS: [Dir; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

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

    fn step(&self, (r, c): Pos, (dr, dc): Dir) -> Option<Pos> {
        Some((r.checked_add_signed(dr)?, c.checked_add_signed(dc)?))
    }

    fn walkable_neighbors(&self, (r, c): Pos) -> Vec<Pos> {
        DIRS.into_iter()
            .filter_map(|(dr, dc)| {
                let new_pos = self.step((r, c), (dr, dc))?;
                self.cell(new_pos)?.is_walkable().then_some(new_pos)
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

    fn shelter_distances(&self) -> Grid<i64> {
        let mut dist = Grid::init(self.grid.rows(), self.grid.cols(), i64::MAX);
        let mut queue = VecDeque::new();

        for shelter in self.positions_of(Cell::Shelter) {
            dist[shelter] = 0;
            queue.push_back(shelter);
        }

        while let Some(pos) = queue.pop_front() {
            let next_dist = dist[pos] + 1;
            for next in self.walkable_neighbors(pos) {
                if dist[next] == i64::MAX {
                    dist[next] = next_dist;
                    queue.push_back(next);
                }
            }
        }

        dist
    }

    fn min_steps_as_army(&self) -> Option<i64> {
        let shelter_distances = self.shelter_distances();
        let heuristic = |pos: &[Pos]| -> i64 {
            pos.iter()
                .map(|&pos| shelter_distances[pos])
                .max()
                .unwrap_or(0)
        };

        let robots = self.positions_of(Cell::Robot);

        let mut heap: BinaryHeap<(Reverse<i64>, i64, Vec<Pos>)> = BinaryHeap::new();
        let mut best_cost: HashMap<Vec<Pos>, i64> = HashMap::new();

        let start_f = heuristic(&robots);
        best_cost.insert(robots.clone(), 0);
        heap.push((Reverse(start_f), 0, robots));

        while let Some((Reverse(_f), cost, robots)) = heap.pop() {
            if cost > best_cost[&robots] {
                continue;
            }

            if robots
                .iter()
                .all(|&pos| self.cell(pos) == Some(Cell::Shelter))
            {
                return Some(cost);
            }

            for dir in DIRS {
                let next_robots: Vec<Pos> = robots
                    .iter()
                    .map(|&pos| {
                        self.step(pos, dir)
                            .filter(|&next| self.cell(next).is_some_and(Cell::is_walkable))
                            .unwrap_or(pos)
                    })
                    .collect();

                let next_cost = cost + 1;
                if next_cost < best_cost.get(&next_robots).copied().unwrap_or(i64::MAX) {
                    let next_f = next_cost + heuristic(&next_robots);
                    best_cost.insert(next_robots.clone(), next_cost);
                    heap.push((Reverse(next_f), next_cost, next_robots));
                }
            }
        }

        None
    }
}

fn parse_regions(input: &str) -> Vec<Region> {
    input.trim().split("\n\n").map(Region::parse).collect()
}

fn part1(input: &str) -> i64 {
    parse_regions(input)
        .iter()
        .map(|region| {
            region
                .positions_of(Cell::Robot)
                .into_iter()
                .map(|robot| {
                    region
                        .min_steps_to_shelter(robot)
                        .expect("robot has no path to a shelter")
                })
                .sum::<i64>()
        })
        .product()
}

fn part2(input: &str) -> i64 {
    parse_regions(input)
        .iter()
        .map(|region| {
            region
                .min_steps_as_army()
                .expect("no path for all robots to reach shelters")
        })
        .product()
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
