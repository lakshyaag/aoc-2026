use std::collections::HashSet;

const INPUT: &str = include_str!("../input.txt");

fn parse_input(input: &str) -> HashSet<(i64, i64)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(j, _)| (i as i64, j as i64))
        })
        .collect()
}

fn count_squares(valid_points: &HashSet<(i64, i64)>, allow_rotation: bool) -> i64 {
    let mut count = 0;

    for &point1 in valid_points {
        for &point2 in valid_points {
            let dx = point2.0 - point1.0;
            let dy = point2.1 - point1.1;

            if dx <= 0 || dy < 0 {
                // Discard edge vector outside of the first quadrant
                continue;
            }

            if !allow_rotation && dy != 0 {
                continue;
            }

            let supposed_point3 = (point1.0 - dy, point1.1 + dx);
            let supposed_point4 = (point2.0 - dy, point2.1 + dx);

            if valid_points.contains(&supposed_point3) && valid_points.contains(&supposed_point4) {
                count += 1;
            }
        }
    }

    count
}

fn part1(input: &str) -> i64 {
    count_squares(&parse_input(input), false)
}

fn part2(input: &str) -> i64 {
    count_squares(&parse_input(input), true)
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
        assert_eq!(part1(SAMPLE), 91);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 196);
    }
}
