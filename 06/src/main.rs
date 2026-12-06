use std::collections::{HashMap, HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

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

fn max_depth(graph: &HashMap<i64, HashSet<i64>>, start: i64) -> HashMap<i64, usize> {
    let mut visited: HashSet<i64> = HashSet::from([start]);
    let mut queue: VecDeque<(i64, usize)> = VecDeque::from([(start, 0)]);
    let mut distance_map: HashMap<i64, usize> = HashMap::from([(start, 0)]);

    while let Some((current, depth)) = queue.pop_front() {
        for &neighbour in &graph[&current] {
            if visited.insert(neighbour) {
                queue.push_back((neighbour, depth + 1));
                distance_map.insert(neighbour, depth + 1);
            }
        }
    }

    distance_map
}

fn part1(input: &str) -> i64 {
    let graph = build_graph(input);

    let mut min_depth = usize::MAX;
    let mut best_node = 0;

    for &start in graph.keys() {
        let distance_map = max_depth(&graph, start);

        if distance_map.values().max().unwrap() < &min_depth {
            min_depth = *distance_map.values().max().unwrap();
            best_node = start;
        }
    }

    best_node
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

fn part2(input: &str, target_id: i64, anchor_coords: [(i64, (i64, i64)); 3]) -> String {
    let graph = build_graph(input);

    let corners = &graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .collect::<Vec<(&i64, &HashSet<i64>)>>();

    let corner_a = *corners[0].0;

    let dist_a = max_depth(&graph, corner_a);

    let corner_b = dist_a
        .iter()
        .filter(|(s, _)| corners.iter().any(|c| *c.0 == **s && *c.0 != corner_a))
        .min_by_key(|(_, d)| *d)
        .unwrap()
        .0
        .clone();

    let dist_b = max_depth(&graph, corner_b);

    let w = dist_a[&corner_b];

    let local_coords: HashMap<i64, (i64, i64)> = graph
        .iter()
        .map(|(node, _)| {
            let da = dist_a[&node];
            let db = dist_b[&node];

            let row = (da + db - w) / 2;
            let col = da - row;

            (*node, (col as i64, row as i64))
        })
        .collect();

    let ac0 = anchor_coords[0].clone();
    for mode in 0..8 {
        let (ox0, oy0) = orient(local_coords[&ac0.0], mode);

        let dx = ac0.1.0 - ox0;
        let dy = ac0.1.1 - oy0;

        let (ox1, oy1) = orient(local_coords[&anchor_coords[1].0], mode);
        let (ox2, oy2) = orient(local_coords[&anchor_coords[2].0], mode);

        if (ox1 + dx, oy1 + dy) == anchor_coords[1].1 && (ox2 + dx, oy2 + dy) == anchor_coords[2].1
        {
            let (ox, oy) = orient(local_coords[&target_id], mode);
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
