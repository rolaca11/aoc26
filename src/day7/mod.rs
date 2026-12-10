use ndarray::{Array2, s};
use ndarray_linalg::LeastSquaresSvd;
use regex::Regex;
use std::collections::HashMap;
use std::fmt::Display;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Debug, Clone)]
struct Equation {
    unknowns: HashMap<String, f64>,
    output: (f64, f64),
}

impl Display for Equation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} = ({},{})",
            self.unknowns
                .iter()
                .map(|(unknown, coefficient)| format!("{}×{}", coefficient, unknown))
                .collect::<Vec<_>>()
                .join(" + "),
            self.output.0,
            self.output.1
        )
    }
}

impl Add<Self> for Equation {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut unknowns = self.unknowns.clone();
        for (unknown, coefficient) in rhs.unknowns {
            unknowns
                .entry(unknown)
                .and_modify(|v| *v += coefficient)
                .or_insert(coefficient);
        }

        Equation {
            unknowns,
            output: (self.output.0 + rhs.output.0, self.output.1 + rhs.output.1),
        }
    }
}

impl Mul<f64> for Equation {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Equation {
            unknowns: self
                .unknowns
                .into_iter()
                .map(|(unknown, coefficient)| (unknown, coefficient * rhs))
                .collect(),
            output: (self.output.0 * rhs, self.output.1 * rhs),
        }
    }
}

impl Neg for Equation {
    type Output = Equation;

    fn neg(self) -> Self::Output {
        self * -1.0
    }
}

impl Sub<Self> for Equation {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self + -rhs
    }
}

fn parse(input: String) -> Vec<Equation> {
    let mut equations: Vec<Equation> = Vec::new();

    let regex_fixed = Regex::new(r"(?m)^([A-Z]+) is at (\d+),(\d+)$").unwrap();
    let regex_relative =
        Regex::new(r"(?m)^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap();
    let regex_between = Regex::new(r"(?m)^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();

    for capture in regex_fixed.captures_iter(&*input) {
        let (_, [id, x, y]) = capture.extract();

        equations.push(Equation {
            unknowns: HashMap::from([(id.to_string(), 1.0)]),
            output: (x.parse().unwrap(), y.parse().unwrap()),
        });
    }

    for capture in regex_relative.captures_iter(&*input) {
        let (_, [id, dx, dy, anchor]) = capture.extract();

        equations.push(Equation {
            unknowns: HashMap::from([(id.to_string(), 1.0), (anchor.to_string(), -1.0)]),
            output: (dx.parse().unwrap(), dy.parse().unwrap()),
        });
    }

    for capture in regex_between.captures_iter(&*input) {
        let (_, [id, a, b]) = capture.extract();

        equations.push(Equation {
            unknowns: HashMap::from([
                (id.to_string(), 2.0),
                (a.to_string(), -1.0),
                (b.to_string(), -1.0),
            ]),
            output: (0.0, 0.0),
        });
    }

    equations
}

fn into_matrix(equations: &Vec<Equation>) -> (Array2<f64>, Vec<String>) {
    let unknowns = {
        let mut v: Vec<_> = equations
            .iter()
            .flat_map(|e| e.unknowns.keys().cloned())
            .collect();
        v.sort();
        v.dedup();
        v
    };

    (
        Array2::from_shape_fn((equations.len(), unknowns.len() + 2), |(row, col)| {
            if col == unknowns.len() {
                return equations[row].output.0;
            }

            if col == unknowns.len() + 1 {
                return equations[row].output.1;
            }

            equations[row]
                .unknowns
                .get(&unknowns[col])
                .copied()
                .unwrap_or(0.0)
        }),
        unknowns,
    )
}

fn solve(matrix: &Array2<f64>, unknowns: &[String]) -> HashMap<String, (f64, f64)> {
    let n = unknowns.len();
    let a = matrix.slice(s![.., ..n]);
    let b = matrix.slice(s![.., n..]);

    let solution = a.least_squares(&b).unwrap().solution;

    unknowns
        .iter()
        .enumerate()
        .map(|(i, name)| {
            (
                name.clone(),
                (solution[(i, 0)].round(), solution[(i, 1)].round()),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        let store = parse(read_to_string("src/day7/example").unwrap());

        for equation in &store {
            println!("{}", equation);
        }
    }

    #[test]
    fn part1_example() {
        let store = parse(read_to_string("src/day7/example").unwrap());

        let (matrix, unknowns) = into_matrix(&store);
        let results = solve(&matrix, &unknowns);

        assert_eq!(results.get("SHOVEL"), Some(&(10185.0, 13797.0)));
    }

    #[test]
    fn part1() {
        let store = parse(read_to_string("src/day7/input").unwrap());

        let (matrix, unknowns) = into_matrix(&store);
        let results = solve(&matrix, &unknowns);

        assert_eq!(results.get("SHOVEL"), Some(&(10473.0, 16877.0)));
    }

    #[test]
    fn part2() {
        let store = parse(read_to_string("src/day7/input").unwrap());

        let (matrix, unknowns) = into_matrix(&store);
        let results = solve(&matrix, &unknowns);

        assert_eq!(results.get("X"), Some(&(12939.0, 11091.0)));
    }
}
