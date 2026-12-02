use std::cmp::Ordering;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
}

impl Ord for Color {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_value = match self {
            Color::R => 6,
            _ => self.value(),
        };

        let other_value = match other {
            Color::R => 6,
            _ => other.value(),
        };

        self_value.cmp(&other_value)
    }
}

impl PartialOrd for Color {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn execute(program: Vec<Color>) -> i32 {
    let mut pos: i32 = 0;

    for step in program {
        pos += (((step.value() - (pos % 6)) - 1).rem_euclid(6)) + 1;
    }

    return pos;
}

fn rearrange(program: Vec<Color>) -> Vec<Color> {
    let mut clone = program.clone();
    clone.sort_by(|a, b| a.cmp(&b));
    clone.reverse();

    clone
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

    #[test]
    fn part2_example1() {
        let input = parse("rybryb");

        assert!(input.is_ok());
        let program = rearrange(input.unwrap());

        assert_eq!(program, parse("rrbbyy").unwrap());
        assert_eq!(execute(program), 32);
    }

    #[test]
    fn part2_example2() {
        let input = parse("vrvbvg");

        assert!(input.is_ok());
        let program = rearrange(input.unwrap());

        assert_eq!(program, parse("rvvvbg").unwrap());
        assert_eq!(execute(program), 33);
    }

    #[test]
    fn part2_example3() {
        let input = parse("groovyyoyo");

        assert!(input.is_ok());
        let program = rearrange(input.unwrap());

        assert_eq!(program, parse("rvgyyyoooo").unwrap());
        assert_eq!(execute(program), 55);
    }

    #[test]
    fn part2_example4() {
        let input = parse("roygbvroygbvroygbv");

        assert!(input.is_ok());
        let program = rearrange(input.unwrap());

        assert_eq!(program, parse("rrrvvvbbbgggyyyooo").unwrap());
        assert_eq!(execute(program), 103);
    }

    #[test]
    fn part2() {
        let input = parse(read_to_string("src/day2/input1").unwrap().as_str());

        assert!(input.is_ok());
        let program = rearrange(input.unwrap());

        assert_eq!(program, parse("rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbgggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo").unwrap());
        assert_eq!(execute(program), 6247);
    }
}
