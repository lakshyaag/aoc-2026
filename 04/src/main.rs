const INPUT: &str = include_str!("../input.txt");

fn calculate_minimum_length(line: &str) -> usize {
    let legible = line
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        .collect::<Vec<(usize, char)>>();

    let mut buckets = Vec::with_capacity(line.len());

    for length in 1..=line.len() {
        buckets.clear();
        buckets.resize(length, None);

        let mut valid = true;

        for (i, ch) in legible.iter() {
            let slot = i % length;
            match buckets[slot] {
                None => buckets[slot] = Some(*ch),
                Some(c) if c == *ch => (),
                Some(_) => {
                    valid = false;
                    break;
                }
            }
        }

        if valid {
            return length;
        }
    }
    line.len()
}

fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(|line| calculate_minimum_length(line) as i64)
        .sum()
}

fn part2(input: &str) -> i64 {
    let merged_line: String = input.lines().collect();

    calculate_minimum_length(&merged_line) as i64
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
        assert_eq!(part1(SAMPLE), 31);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 16);
    }
}
