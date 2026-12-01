
struct Occurrence {
    count: usize,
    id: i32,
}

fn count_occurrences(mut ids: Vec<i32>) -> Vec<Occurrence> {
    ids.sort();

    let mut occurrences: Vec<Occurrence> = ids.chunk_by(|a, b| a == b)
        .map(|items| Occurrence {count: items.iter().count(), id: items[0]})
        .collect();

    occurrences.sort_by(|a, b| a.count.cmp(&b.count));

    occurrences
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;
    use super::*;

    #[test]
    fn part1_example() {
        let input = read_to_string("src/day1/example1").expect("Something went wrong reading the file");
        let ids = input.lines().map(|line| line.parse().expect("parse error"))
            .collect::<Vec<i32>>();


        assert_eq!(count_occurrences(ids).iter().rev().take(3).map(|x| x.id).product::<i32>(), 186276);
    }

    #[test]
    fn part1() {
        let input = read_to_string("src/day1/input1").expect("Something went wrong reading the file");
        let ids = input.lines().map(|line| line.parse().expect("parse error"))
            .collect::<Vec<i32>>();


        assert_eq!(count_occurrences(ids).iter().rev().take(3).map(|x| x.id).product::<i32>(), 609261609);
    }

    #[test]
    fn part2_example() {
        let input = read_to_string("src/day1/example1").expect("Something went wrong reading the file");
        let ids = input.lines().map(|line| line.parse().expect("parse error"))
            .collect::<Vec<i32>>();


        assert_eq!(count_occurrences(ids).iter().take(3).map(|x| x.id).product::<i32>(), 193050);
    }

    #[test]
    fn part2() {
        let input = read_to_string("src/day1/input1").expect("Something went wrong reading the file");
        let ids = input.lines().map(|line| line.parse().expect("parse error"))
            .collect::<Vec<i32>>();


        assert_eq!(count_occurrences(ids).iter().take(3).map(|x| x.id).product::<i32>(), 136550880);
    }
}
