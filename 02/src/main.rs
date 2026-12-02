use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");

fn part1(input: &str) -> usize {
    const PATH: &str = "roygbv";

    let mut distance = 0;
    let mut current = 0;

    for char in input.trim().chars() {
        let target = PATH.find(char).unwrap();

        // Count distance by wrapping around the path
        let step = (target + PATH.len() - current) % PATH.len();

        let step = if step == 0 { PATH.len() } else { step };

        distance += step;

        // Update the current position
        current = target;
    }

    distance
}

fn part2(input: &str) -> usize {
    const PATH: &str = "roygbv";

    let mut distance = 0;
    let mut current = 0;

    let mut possible_colors = HashMap::<char, usize>::new();

    // Count the number of each color in the input
    for char in input.trim().chars() {
        *possible_colors.entry(char).or_insert(0) += 1;
    }

    for _ in 0..input.trim().len() {
        let best_step: (char, usize) = possible_colors
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(char, _)| {
                let step = (PATH.find(*char).unwrap() + PATH.len() - current) % PATH.len();
                let step = if step == 0 { PATH.len() } else { step };

                (*char, step)
            })
            .max_by_key(|(_, distance)| *distance)
            .unwrap();

        distance += best_step.1;
        current = PATH.find(best_step.0).unwrap();

        *possible_colors.entry(best_step.0).or_insert(0) -= 1;
    }

    distance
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
        assert_eq!(part1(SAMPLE), 21);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 33);
    }
}
