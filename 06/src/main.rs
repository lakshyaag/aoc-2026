use std::collections::{HashMap, HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

struct LocalGrid {
    w: usize,
    h: usize,
    dist_a: HashMap<i64, usize>,
    dist_b: HashMap<i64, usize>,
}

impl LocalGrid {
    fn coord(&self, node: i64) -> (i64, i64) {
        let da = self.dist_a[&node];
        let db = self.dist_b[&node];

        let row = (da + db - self.w) / 2;
        let col = da - row;

        (col as i64, row as i64)
    }

    fn from_graph(graph: &HashMap<i64, HashSet<i64>>) -> Self {
        let corners = graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() == 2)
            .map(|(&id, _)| id)
            .collect::<Vec<i64>>();

        let corner_a = corners[0];

        let dist_a = bfs(&graph, corner_a);

        let corner_b = *corners[1..].iter().min_by_key(|&c| dist_a[c]).unwrap();

        let dist_b = bfs(&graph, corner_b);

        let w = dist_a[&corner_b];
        let h = dist_a.values().max().unwrap() - w;

        Self {
            w,
            h,
            dist_a,
            dist_b,
        }
    }
}

fn build_graph(input: &str) -> HashMap<i64, HashSet<i64>> {
    let mut graph: HashMap<i64, HashSet<i64>> = HashMap::new();

    for line in input.lines() {
        let (source, destinations) = line.split_once('-').unwrap();
        let source = source.parse::<i64>().unwrap();

        for dest in destinations.split(',').map(|d| d.parse::<i64>().unwrap()) {
            graph.entry(source).or_default().insert(dest);
            graph.entry(dest).or_default().insert(source);
        }
    }

    graph
}

fn bfs(graph: &HashMap<i64, HashSet<i64>>, start: i64) -> HashMap<i64, usize> {
    let mut queue: VecDeque<(i64, usize)> = VecDeque::from([(start, 0)]);
    let mut distance_map: HashMap<i64, usize> = HashMap::from([(start, 0)]);

    while let Some((current, depth)) = queue.pop_front() {
        for &neighbour in &graph[&current] {
            if !distance_map.contains_key(&neighbour) {
                queue.push_back((neighbour, depth + 1));
                distance_map.insert(neighbour, depth + 1);
            }
        }
    }

    distance_map
}

fn orient((x, y): (i64, i64), mode: usize) -> (i64, i64) {
    match mode {
        0 => (x, y),
        1 => (-x, y),
        2 => (x, -y),
        3 => (-x, -y),
        4 => (y, x),
        5 => (-y, x),
        6 => (y, -x),
        7 => (-y, -x),
        _ => panic!("Invalid mode: {}", mode),
    }
}

fn part1(input: &str) -> i64 {
    let graph = build_graph(input);
    let grid = LocalGrid::from_graph(&graph);

    let middle = (grid.w as i64 / 2, grid.h as i64 / 2);

    for &node in graph.keys() {
        let (x, y) = grid.coord(node);
        if (x, y) == middle {
            return node;
        }
    }

    panic!("Middle node not found");
}

fn part2(input: &str, target_id: i64, anchor_coords: [(i64, (i64, i64)); 3]) -> String {
    let graph = build_graph(input);
    let grid = LocalGrid::from_graph(&graph);

    let (id0, (tx0, ty0)) = anchor_coords[0];

    for mode in 0..8 {
        let (ox0, oy0) = orient(grid.coord(id0), mode);

        let dx = tx0 - ox0;
        let dy = ty0 - oy0;

        if anchor_coords[1..].iter().all(|&(id, target)| {
            let (ox, oy) = orient(grid.coord(id), mode);
            (ox + dx, oy + dy) == target
        }) {
            let (ox, oy) = orient(grid.coord(target_id), mode);
            return format!("{},{}", ox + dx, oy + dy);
        }
    }

    panic!("Target ID {} not found", target_id);
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!(
        "Part 2: {}",
        part2(INPUT, 2026, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(SAMPLE, 7, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]),
            "12,22"
        );
    }
}
