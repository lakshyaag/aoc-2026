use std::cmp::Reverse;
use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");

fn count_numbers(input: &str) -> Vec<(i64, usize)> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        let num = line.parse::<i64>().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| Reverse(count));
    entries
}

fn part1(input: &str) -> i64 {
    count_numbers(input)
        .iter()
        .take(3)
        .map(|(num, _)| num)
        .product()
}

fn part2(input: &str) -> i64 {
    count_numbers(input)
        .iter()
        .rev()
        .take(3)
        .map(|(num, _)| num)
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
        assert_eq!(part1(SAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 193050);
    }
}
