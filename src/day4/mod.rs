use std::cmp::max;
use std::collections::{HashMap, HashSet};

#[derive(Eq, Debug, Clone, Hash)]
enum Instruction {
    R,
    G,
    B,
    V,
    O,
    Y,
    N,
}

type Barcode = Vec<Instruction>;

impl Instruction {
    fn parse(input: char) -> Instruction {
        match input {
            'r' => Instruction::R,
            'g' => Instruction::G,
            'b' => Instruction::B,
            'o' => Instruction::O,
            'y' => Instruction::Y,
            'v' => Instruction::V,
            '?' => Instruction::N,
            _ => panic!("Unknown instruction {}", input),
        }
    }

    fn same(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }

    fn to_char(&self) -> char {
        match self {
            Instruction::R => 'r',
            Instruction::G => 'g',
            Instruction::B => 'b',
            Instruction::O => 'o',
            Instruction::Y => 'y',
            Instruction::V => 'v',
            Instruction::N => '?',
        }
    }
}

impl PartialEq for Instruction {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
            || matches!(self, &Instruction::N)
            || matches!(other, &Instruction::N)
    }
}

fn parse(input: &str) -> Barcode {
    input.chars().map(|c| Instruction::parse(c)).collect()
}

fn find_modulus(barcode: Barcode) -> Result<usize, String> {
    let mut positions: HashMap<usize, Instruction> = HashMap::new();
    let mut distinct_items: HashSet<Instruction> = HashSet::new();

    for (i, inst) in barcode.iter().enumerate() {
        if Instruction::N.same(inst) {
            continue;
        }

        positions.insert(i, inst.clone());
        distinct_items.insert(inst.clone());
    }

    'outer: for modulus in distinct_items.len()..=barcode.len() {
        let mut interpolated_barcode = vec![Instruction::N; modulus];
        for (position, instruction) in positions.iter() {
            if interpolated_barcode[*position % modulus] == *instruction {
                interpolated_barcode[*position % modulus] = instruction.clone();
            } else {
                continue 'outer;
            }
        }

        let line: String = interpolated_barcode.iter().map(Instruction::to_char).collect();
        println!("{line}");

        return Ok(max(modulus, 1));
    }

    Err("No modulus found".to_string())
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_instruction_eq() {
        assert_eq!(Instruction::parse('r'), Instruction::R);
        assert_eq!(Instruction::parse('r'), Instruction::N);
        assert_eq!(Instruction::parse('?'), Instruction::R);
        assert_ne!(Instruction::parse('r'), Instruction::B);
    }

    #[test]
    fn test_assert_matches() {
        assert_eq!(parse("rgb"), parse("?gb"));
        assert_ne!(parse("rgr"), parse("?gb"));
    }

    #[test]
    fn part1_example1() {
        let barcode = parse(read_to_string("src/day4/example1").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(3));
    }

    #[test]
    fn part1_example2() {
        let barcode = parse(read_to_string("src/day4/example2").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(2));
    }

    #[test]
    fn part1_example3() {
        let barcode = parse(read_to_string("src/day4/example3").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(5));
    }

    #[test]
    fn part1_example4() {
        let barcode = parse(read_to_string("src/day4/example4").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(4));
    }

    #[test]
    fn part1_example5() {
        let barcode = parse(read_to_string("src/day4/example5").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(1));
    }

    #[test]
    fn part1_example6() {
        let barcode = parse(read_to_string("src/day4/example6").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(1));
    }

    #[test]
    fn part1_example7() {
        let barcode = parse(read_to_string("src/day4/example7").unwrap().trim());

        assert_eq!(find_modulus(barcode), Ok(2));
    }

    #[test]
    fn part1_example() {
        let total: usize = read_to_string("src/day4/example")
            .unwrap()
            .lines()
            .map(|line| find_modulus(parse(line)).unwrap())
            .sum();

        assert_eq!(total, 16);
    }

    #[test]
    fn part1() {
        let total: usize = read_to_string("src/day4/input")
            .unwrap()
            .lines()
            .map(|line| find_modulus(parse(line)).unwrap())
            .sum();

        assert_eq!(total, 8135);
    }

    #[test]
    fn part2_example8() {
        let total: usize = find_modulus(parse(read_to_string("src/day4/example8")
            .unwrap()
            .replace('\n', "").as_str())).unwrap();

        assert_eq!(total, 16);
    }

    #[test]
    fn part2() {
        let total: usize = find_modulus(parse(read_to_string("src/day4/input")
            .unwrap()
            .replace('\n', "").as_str())).unwrap();

        assert_eq!(total, 1782);
    }
}
