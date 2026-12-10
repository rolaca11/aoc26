fn generate_password(seed: String, start: usize, length: usize) -> String {
    let mut password = seed.chars().collect::<Vec<char>>();
    let mut step = 0;

    loop {
        let mut slice = password[step ..step + 1 + step].to_vec();
        slice.reverse();

        password.extend(slice.iter());

        if password.len() >= start + length {
            break;
        }

        step += 1;
    }

    password[start..start + length].iter().collect()
}

fn parse(input: String) -> (String, usize, usize) {
    let lines = input.lines().collect::<Vec<_>>();

    (
        lines[0][6..].to_string(),
        lines[1][16..].parse::<usize>().unwrap() - 1,
        lines[2][17..].parse().unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        assert_eq!(
            parse(read_to_string("src/day8/example").unwrap()),
            ("abcde".to_string(), 59, 8)
        );
    }

    #[test]
    fn test_generate_password() {
        assert_eq!(
            generate_password("abcde".to_string(), 59, 8),
            "dceacbed".to_string()
        )
    }

    #[test]
    fn part1 () {
        let (seed, start, length) = parse(read_to_string("src/day8/input").unwrap());

        assert_eq!(generate_password(seed, start, length), "pbbkcsppkvwspbtv");
    }
}
