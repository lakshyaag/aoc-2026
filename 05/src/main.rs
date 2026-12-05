use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};

const INPUT: &str = include_str!("../input.txt");

fn process_move(number: i64, move_: &str) -> i64 {
    let num_digits = number.to_string().len();

    match move_ {
        m if m.len() == 1 => (number.to_string() + &m).parse::<i64>().unwrap(),
        m if m.starts_with("*") => m[1..].parse::<i64>().unwrap() * number,
        m if m.starts_with("/") => number / m[1..].parse::<i64>().unwrap(),
        m if m.contains("->") => {
            let (from, to) = m.split_once("->").unwrap();
            number.to_string().replace(from, to).parse::<i64>().unwrap()
        }
        "oct" => format!("{:o}", number).parse::<i64>().unwrap(),
        "bksp" => {
            if num_digits == 1 {
                0
            } else {
                number.to_string()[..num_digits - 1].parse::<i64>().unwrap()
            }
        }
        _ => number,
    }
}

fn part1(input: &str) -> i64 {
    let move_list = input
        .split_whitespace()
        .map(|x| x.trim_matches(|c| c == '[' || c == ']'))
        .collect::<Vec<&str>>();

    let mut distinct_results = HashMap::new();

    for combo in (1..=3).flat_map(|k| (0..k).map(|_| move_list.iter()).multi_cartesian_product()) {
        let mut start_number = 0;
        for move_ in combo.iter() {
            start_number = process_move(start_number, move_);
        }
        distinct_results
            .entry(start_number)
            .or_insert(vec![])
            .push(combo);
    }

    distinct_results.keys().sum()
}

fn part2(input: &str) -> i64 {
    let move_list = input
        .split_whitespace()
        .map(|x| x.trim_matches(|c| c == '[' || c == ']'))
        .collect::<Vec<&str>>();

    let mut visited = HashSet::<i64>::new();
    let mut queue = VecDeque::<i64>::new();

    visited.insert(0);
    queue.push_back(0);

    while let Some(current) = queue.pop_front() {
        for mv in move_list.iter() {
            let next = process_move(current, mv);

            if next <= 9999 && visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    visited.iter().sum()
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
        assert_eq!(part1(SAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 35332647);
    }
}
