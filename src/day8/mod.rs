fn parse(input: String) -> (String, i64, i64) {
    let lines = input.lines().collect::<Vec<_>>();

    (
        lines[0][6..].to_string(),
        lines[1][16..].parse().unwrap(),
        lines[2][17..].parse().unwrap(),
    )
}

fn inverse_termial(n: i64) -> f64 {
    (((n as f64) * 8.0 + 1.0).sqrt() - 1.0) / 2.0
}

fn termial(n: i64) -> i64 {
    (n * (n + 1)) / 2
}

///
/// | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
/// |---|---|---|---|---|---|---|---|---|---|----|----|----|----|----|----|----|----|----|----|----|
/// | 0 | 1 | 0 | 2 | 1 | 0 | 3 | 2 | 1 | 0 | 4  | 3  | 2  | 1  | 0  | 5  | 4  | 3  | 2  | 1  | 0  |
/// | 0 | 1 | 1 | 2 | 2 | 2 | 3 | 3 | 3 | 3 | 4  | 4  | 4  | 4  | 4  | 5  | 5  | 5  | 5  | 5  | 5  |
fn source(seed_len: usize, n: i64) -> i64 {
    if n < seed_len as i64 {
        return n;
    }

    let n = n - seed_len as i64;
    let step = inverse_termial(n + 1).ceil() as i64;
    (step - 1) + (step - ((n - termial(step - 1)) % (step)) - 1)
}

fn infer_seed_location(seed_len: usize, n: i64) -> usize {
    let mut i = source(seed_len, n);

    while i >= seed_len as i64 {
        i = source(seed_len, i);
    }

    i as usize
}

fn infer_password(seed: String, start: i64, length: i64) -> String {
    let char = seed.chars().collect::<Vec<_>>();

    let mut result = vec![];
    for i in start - 1..start - 1 + length {
        result.push(char[infer_seed_location(seed.len(), i)]);
    }

    result.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        assert_eq!(
            parse(read_to_string("src/day8/example").unwrap()),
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
        let (seed, start, length) = parse(read_to_string("src/day8/example").unwrap());

        assert_eq!(
            infer_password(seed, start as i64, length as i64),
            "dceacbed"
        );
    }

    #[test]
    fn part1() {
        let (seed, start, length) = parse(read_to_string("src/day8/input").unwrap());

        assert_eq!(infer_password(seed, start as i64, length as i64), "pbbkcsppkvwspbtv");
    }

    #[test]
    fn part2_example() {
        let (seed, start, length) = parse(read_to_string("src/day8/example").unwrap());

        assert_eq!(
            infer_password(seed, start + 100000000000000, length),
            "edebcaac"
        );
    }

    #[test]
    fn part2() {
        let (seed, start, length) = parse(read_to_string("src/day8/input").unwrap());

        assert_eq!(
            infer_password(seed, start + 100_000_000_000_000, length),
            "kpsctvwsckbtvwps"
        );
    }
}
