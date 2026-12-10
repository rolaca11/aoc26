fn parse(input: &String) -> (String, u64, u64) {
    let lines = input.lines().collect::<Vec<_>>();

    (
        lines[0][6..].to_string(),
        lines[1][16..].parse().unwrap(),
        lines[2][17..].parse().unwrap(),
    )
}

fn inverse_termial(n: u64) -> u64 {
    ((((n as u128) * 8 + 1).isqrt() - 1) / 2) as u64
}

fn termial(n: u64) -> u64 {
    (n * (n + 1)) / 2
}

///
/// | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
/// |---|---|---|---|---|---|---|---|---|---|----|----|----|----|----|----|----|----|----|----|----|
/// | 0 | 1 | 0 | 2 | 1 | 0 | 3 | 2 | 1 | 0 | 4  | 3  | 2  | 1  | 0  | 5  | 4  | 3  | 2  | 1  | 0  |
/// | 0 | 1 | 1 | 2 | 2 | 2 | 3 | 3 | 3 | 3 | 4  | 4  | 4  | 4  | 4  | 5  | 5  | 5  | 5  | 5  | 5  |
fn source(seed_len: u64, n: u64) -> u64 {
    if n < seed_len {
        return n;
    }

    let n = n - seed_len;
    let step = inverse_termial(n);
    let block_start = termial(step);
    let offset = n - block_start;

    2 * step - offset
}

fn infer_seed_location(seed_len: u64, n: u64) -> usize {
    let mut i = n;

    while i >= seed_len {
        i = source(seed_len, i);
    }

    i as usize
}

fn infer_password(seed: &String, start: u64, length: u64) -> String {
    let chars: Vec<char> = seed.chars().collect();
    (start - 1..start - 1 + length)
        .map(|i| chars[infer_seed_location(chars.len() as u64, i)])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        assert_eq!(
            parse(&read_to_string("src/day8/example").unwrap()),
            ("abcde".to_string(), 60, 8)
        );
    }

    #[test]
    fn test_which_step() {
        assert_eq!(source(5, 5 + 0), 0 + 0);
        assert_eq!(source(5, 5 + 1), 1 + 1);
        assert_eq!(source(5, 5 + 2), 1 + 0);
        assert_eq!(source(5, 5 + 9), 3 + 0);
        assert_eq!(source(5, 5 + 10), 4 + 4);
        assert_eq!(source(5, 5 + 12), 4 + 2);
        assert_eq!(source(5, 5 + 14), 4 + 0);
        assert_eq!(source(5, 5 + 15), 5 + 5);
        assert_eq!(source(5, 5 + 17), 5 + 3);
        assert_eq!(source(5, 5 + 20), 5 + 0);
        assert_eq!(source(5, 5 + 62), 10 + 3);
    }

    #[test]
    fn test_infer_seed_location() {
        assert_eq!(infer_seed_location(5, 5), 0);
        assert_eq!(infer_seed_location(5, 6), 2);
        assert_eq!(infer_seed_location(5, 7), 1);
        assert_eq!(infer_seed_location(5, 8), 4);
        assert_eq!(infer_seed_location(5, 9), 3);
        assert_eq!(infer_seed_location(5, 12), 0);
        assert_eq!(infer_seed_location(5, 18), 0);
        assert_eq!(infer_seed_location(5, 59), 3);
        assert_eq!(infer_seed_location(5, 60), 2);
        assert_eq!(infer_seed_location(5, 61), 4);
        assert_eq!(infer_seed_location(5, 62), 0);
    }

    #[test]
    fn part1_example() {
        let (seed, start, length) = parse(&read_to_string("src/day8/example").unwrap());

        assert_eq!(
            infer_password(&seed, start, length),
            "dceacbed"
        );
    }

    #[test]
    fn part1() {
        let (seed, start, length) = parse(&read_to_string("src/day8/input").unwrap());

        assert_eq!(infer_password(&seed, start, length), "pbbkcsppkvwspbtv");
    }

    #[test]
    fn part2_example() {
        let (seed, start, length) = parse(&read_to_string("src/day8/example").unwrap());

        assert_eq!(
            infer_password(&seed, start + 100000000000000, length),
            "edebcaac"
        );
    }

    #[test]
    fn part2() {
        let (seed, start, length) = parse(&read_to_string("src/day8/input").unwrap());

        assert_eq!(
            infer_password(&seed, start + 100_000_000_000_000, length),
            "kpsctvwsckbtvwps"
        );
    }
}
