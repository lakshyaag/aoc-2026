const INPUT: &str = include_str!("../input.txt");

fn parse_input(input: &str) -> (String, i64, i64) {
    let mut values = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1.trim());
    (
        values.next().unwrap().to_string(),
        values.next().unwrap().parse::<i64>().unwrap(),
        values.next().unwrap().parse::<i64>().unwrap(),
    )
}

fn char_at_index(seed: &str, mut index: u64) -> char {
    let len = seed.len() as u64;

    while index >= len {
        let d = index - len;

        let k = ((8 * d + 1).isqrt() - 1) / 2;

        let offset = d - k * (k + 1) / 2;

        index = 2 * k - offset;
    }

    seed.chars().nth(index as usize).unwrap()
}

fn part1(input: &str) -> String {
    let (seed, password_start, password_length) = parse_input(input);
    let mut pass_word = seed.clone();

    let mut step = 0;
    while (pass_word.len() as i64) < (password_start + password_length) {
        let extracted = pass_word[step..step + step + 1].to_string();
        step += 1;
        pass_word.push_str(&extracted.chars().rev().collect::<String>())
    }

    pass_word[((password_start - 1) as usize)
        ..((password_start - 1) as usize + (password_length as usize))]
        .to_string()
}

fn part2(input: &str) -> String {
    let (seed, password_start, password_length) = parse_input(input);
    let new_password_start = password_start + 100000000000000;

    (new_password_start - 1..(new_password_start - 1 + password_length))
        .map(|i| char_at_index(&seed, i as u64))
        .collect::<String>()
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
        assert_eq!(part1(SAMPLE), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), "edebcaac");
    }
}
