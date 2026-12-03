use std::cmp::{max, min};
use std::fmt::Write;

struct Map {
    trees: Vec<Vec<bool>>,
    size: usize,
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
        if max(start.0, start.1) + size > self.size {
            return false;
        }

        let end = (start.0 + size - 1, start.1 + size - 1);

        self.trees[start.0][start.1]
            && self.trees[end.0][start.1]
            && self.trees[start.0][end.1]
            && self.trees[end.0][end.1]
    }

    fn count_rotated_squares_at(&self, start: (usize, usize), distance: i32) -> usize {
        let mut count = 0;

        for y in 0..distance {
            let x = distance - y;
            if self.has_tree((start.0 as i32, start.1 as i32))
                && self.has_tree(((start.0 as i32) + y, (start.1 as i32) + x))
                && self.has_tree(((start.0 as i32) + x, (start.1 as i32) - y))
                && self.has_tree(((start.0 as i32) + distance, (start.1 as i32) + x - y))
            {
                count += 1;
            }
        }

        count
    }

    fn has_tree(&self, pos: (i32, i32)) -> bool {
        if pos.0 < 0 || pos.1 < 0 || pos.0 >= self.size as i32 || pos.1 >= self.size as i32 {
            return false;
        }

        self.trees[pos.0 as usize][pos.1 as usize]
    }

    fn count_rotated_squares(&self) -> usize {
        let mut squares: usize = 0;

        for row in 0..(self.size - 1) {
            for col in 0..(self.size - 1) {
                let max_size = self.size - min(col, row);
                for size in 1..=max_size {
                    squares += self.count_rotated_squares_at((row, col), size as i32);
                }
            }
        }

        squares
    }

    fn count_squares(&self) -> usize {
        let mut squares: usize = 0;

        for row in 0..self.size {
            for col in 0..self.size {
                let max_size = self.size - min(col, row);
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

        println!("{}", map.print());

        assert!(map.is_square((0, 0), 5));
        assert!(!map.is_square((0, 0), 4));
        assert!(!map.is_square((1, 0), 4));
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

    #[test]
    fn part2_example1() {
        let map = parse(read_to_string("src/day3/example1").unwrap());

        assert_eq!(map.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example4() {
        let map = parse(read_to_string("src/day3/example4").unwrap());

        assert_eq!(map.count_rotated_squares(), 5);
    }

    #[test]
    fn part2_example11() {
        let map = parse(read_to_string("src/day3/example11").unwrap());

        assert_eq!(map.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example12() {
        let map = parse(read_to_string("src/day3/example12").unwrap());

        assert_eq!(map.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example13() {
        let map = parse(read_to_string("src/day3/example13").unwrap());

        assert_eq!(map.count_rotated_squares(), 1);
    }

    #[test]
    fn part2_example14() {
        let map = parse(read_to_string("src/day3/example14").unwrap());

        assert_eq!(map.count_rotated_squares(), 6);
    }

    #[test]
    fn part2_example15() {
        let map = parse(read_to_string("src/day3/example15").unwrap());

        assert_eq!(map.count_rotated_squares(), 196);
    }

    #[test]
    fn part2_example16() {
        let map = parse(read_to_string("src/day3/example16").unwrap());

        assert_eq!(map.count_rotated_squares(), 6);
    }

    #[test]
    fn part2() {
        let map = parse(read_to_string("src/day3/input1").unwrap());

        assert_eq!(map.count_rotated_squares(), 906);
    }
}
