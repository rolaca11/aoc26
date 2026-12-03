use std::cmp::{max, min};
use std::fmt::Write;

struct Map {
    trees: Vec<Vec<bool>>,
    size: usize
}

impl Map {
    fn print(&self) -> String {
        let mut result = String::new();

        for line in &self.trees {
            for &item in line {
                if item {
                    let _ = write!(&mut result, "{}", "#");
                } else {
                    let _ = write!(&mut result, "{}", ".");
                }
            }
            let _ = writeln!(&mut result);
        }

        result
    }
    
    fn is_square(&self, start: (usize, usize), size: usize) -> bool {
        assert!(max(start.0, start.1) + size <= self.size);

        let end = (start.0 + size - 1, start.1 + size - 1);

        self.trees[start.0][start.1] &&
        self.trees[end.0][start.1] &&
        self.trees[start.0][end.1] &&
        self.trees[end.0][end.1]
    }

    fn count_squares(&self) -> usize {
        let mut squares: usize = 0;

        for row in 0..self.size {
            for col in 0..self.size {
                let max_size = self.size - max(col, row);
                for size in 2..=max_size {
                    if self.is_square((row, col), size) {
                        squares += 1;
                    }
                }
            }
        }

        squares
    }
}

fn parse(input: String) -> Map {
    let size = input.lines().count();
    let mut trees: Vec<Vec<bool>> = vec![vec![false; size]; size];

    for (y, row) in input.lines().enumerate() {
        for (x, col) in row.chars().enumerate() {
            if col == '#' {
                trees[y][x] = true;
            }
        }
    }

    Map { trees, size }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_is_square() {
        let map = parse(read_to_string("src/day3/example1").unwrap());

        assert!(map.is_square((0,0), 5));
        assert!(!map.is_square((0,0), 4));
        assert!(!map.is_square((1,0), 4));
    }

    #[test]
    fn part1_example1() {
        let map = parse(read_to_string("src/day3/example1").unwrap());

        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn part1_example2() {
        let map = parse(read_to_string("src/day3/example2").unwrap());

        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn part1_example3() {
        let map = parse(read_to_string("src/day3/example3").unwrap());

        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn part1_example4() {
        let map = parse(read_to_string("src/day3/example4").unwrap());

        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn part1_example5() {
        let map = parse(read_to_string("src/day3/example5").unwrap());

        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn part1_example6() {
        let map = parse(read_to_string("src/day3/example6").unwrap());

        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn part1_example7() {
        let map = parse(read_to_string("src/day3/example7").unwrap());

        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn part1_example8() {
        let map = parse(read_to_string("src/day3/example8").unwrap());

        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn part1_example9() {
        let map = parse(read_to_string("src/day3/example9").unwrap());

        assert_eq!(map.count_squares(), 5);
    }

    #[test]
    fn part1_example10() {
        let map = parse(read_to_string("src/day3/example10").unwrap());

        assert_eq!(map.count_squares(), 30);
    }

    #[test]
    fn part1() {
        let map = parse(read_to_string("src/day3/input1").unwrap());

        assert_eq!(map.count_squares(), 275);
    }
}
