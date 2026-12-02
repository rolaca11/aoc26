#[derive(Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    fn value(&self) -> i32 {
        match *self {
            Color::R => 0,
            Color::O => 1,
            Color::Y => 2,
            Color::G => 3,
            Color::B => 4,
            Color::V => 5,
        }
    }

    fn of(position: i32) -> Result<Color, &'static str> {
        match position % 6 {
            0 => Ok(Color::R),
            1 => Ok(Color::O),
            2 => Ok(Color::Y),
            3 => Ok(Color::G),
            4 => Ok(Color::B),
            5 => Ok(Color::V),
            _ => Err("Invalid position"),
        }
    }
}

fn execute(program: Vec<Color>) -> i32 {
    let mut pos: i32 = 0;

    for step in program {
        pos += (((step.value() - (pos % 6)) - 1).rem_euclid(6)) + 1;
    }

    return pos;
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;
    use crate::day2::*;

    fn parse(input: &str) -> Result<Vec<Color>, &'static str> {
        input.chars()
            .map(|c| match c {
                'r' => Ok(Color::R),
                'o' => Ok(Color::O),
                'y' => Ok(Color::Y),
                'g' => Ok(Color::G),
                'b' => Ok(Color::B),
                'v' => Ok(Color::V),
                _ => Err("Invalid input"),
            })
            .collect::<Result<Vec<_>, _>>()
    }

    #[test]
    fn part1_example1() {
        let input = parse("obbvb");

        assert!(input.is_ok());
        assert_eq!(execute(input.unwrap()), 16);
    }

    #[test]
    fn part1_example2() {
        let input = parse("roygbv");

        assert!(input.is_ok());
        assert_eq!(execute(input.unwrap()), 11);
    }

    #[test]
    fn part1_example3() {
        let input = parse("vbgyor");

        assert!(input.is_ok());
        assert_eq!(execute(input.unwrap()), 30);
    }

    #[test]
    fn part1_example4() {
        let input = parse("vvvvvv");

        assert!(input.is_ok());
        assert_eq!(execute(input.unwrap()), 35);
    }

    #[test]
    fn part1() {
        let input = parse(read_to_string("src/day2/input1").unwrap().as_str());

        assert!(input.is_ok());
        assert_eq!(execute(input.unwrap()), 3756);
    }
}
