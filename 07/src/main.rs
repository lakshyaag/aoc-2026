use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");

fn parse_coords(s: &str) -> (f64, f64) {
    let (x, y) = s.trim().split_once(",").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

struct Row<'a> {
    coeffs: HashMap<&'a str, f64>,
    rhs_x: f64,
    rhs_y: f64,
}

impl<'a> Row<'a> {
    fn from_line(line: &'a str) -> Self {
        let mut coeffs: HashMap<&'a str, f64> = HashMap::new();

        let (rhs_x, rhs_y) = if let Some((loc, coords)) = line.split_once(" is at ") {
            coeffs.insert(loc, 1.0);
            parse_coords(coords)
        } else if let Some((loc, between)) = line.split_once(" is between ") {
            let (left, right) = between.split_once(" and ").unwrap();
            *coeffs.entry(loc).or_default() += 2.0;
            *coeffs.entry(left).or_default() -= 1.0;
            *coeffs.entry(right).or_default() -= 1.0;
            (0.0, 0.0)
        } else {
            let (loc, delta_from) = line.split_once(" is ").unwrap();
            let (delta, from) = delta_from.split_once(" from ").unwrap();
            *coeffs.entry(loc).or_default() += 1.0;
            *coeffs.entry(from).or_default() -= 1.0;
            parse_coords(delta)
        };
        coeffs.retain(|_, v| v.abs() > 1e-9);
        Self {
            coeffs,
            rhs_x,
            rhs_y,
        }
    }

    fn scale(&mut self, divisor: f64) {
        for v in self.coeffs.values_mut() {
            *v /= divisor;
        }
        self.rhs_x /= divisor;
        self.rhs_y /= divisor;
    }

    fn subtract(&mut self, other: &Row<'a>, factor: f64) {
        for (&var, &val) in &other.coeffs {
            let entry = self.coeffs.entry(var).or_default();
            *entry -= factor * val;
            if entry.abs() < 1e-9 {
                self.coeffs.remove(var);
            }
        }

        self.rhs_x -= factor * other.rhs_x;
        self.rhs_y -= factor * other.rhs_y;
    }
}

fn solve_linear<'a>(target: &str, input: &str) -> Option<(i64, i64)> {
    let mut pivots: HashMap<&str, Row> = HashMap::new();

    for line in input.lines() {
        let mut row = Row::from_line(line);

        while let Some(&p) = row.coeffs.keys().find(|&&v| pivots.contains_key(v)) {
            let factor = row.coeffs[p];
            row.subtract(&pivots[p], factor);
        }

        let Some((&pv, &val)) = row
            .coeffs
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        else {
            continue;
        };
        row.scale(val);

        for existing in pivots.values_mut() {
            if let Some(&factor) = existing.coeffs.get(pv) {
                existing.subtract(&row, factor);
            }
        }

        pivots.insert(pv, row);
    }

    let row = pivots.get(target)?;
    (row.coeffs.len() == 1).then(|| (row.rhs_x.round() as i64, row.rhs_y.round() as i64))
}

fn part1(input: &str) -> String {
    let (x, y) = solve_linear("SHOVEL", input).unwrap();
    format!("{x},{y}")
}

fn part2(input: &str) -> String {
    let (x, y) = solve_linear("X", input).unwrap_or((0, 0));
    format!("{x},{y}")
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
        assert_eq!(part1(SAMPLE), "10185,13797");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), "0,0");
    }
}
