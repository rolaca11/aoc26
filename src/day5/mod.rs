use crate::day5::operations::*;
use std::collections::HashMap;
use std::rc::Rc;

mod operations;

fn parse(input: String) -> Vec<Rc<dyn Operation>> {
    input.split(' ').map(parse_operation).collect()
}

fn combination_result(operations: &Vec<Rc<dyn Operation>>, initial: Option<i32>) -> i32 {
    let mut result: i32 = initial.unwrap_or(0);

    for operation in operations {
        result = operation.execute(result);
    }

    result
}

fn find_combinations(
    source: Vec<Rc<dyn Operation>>,
    operations: &Vec<Rc<dyn Operation>>,
    combinations: &mut HashMap<i32, Vec<Rc<dyn Operation>>>,
    max: Option<i32>,
) {
    let mut new_combinations: Vec<Vec<Rc<dyn Operation>>> = vec![];

    for operation in operations {
        let combination = &mut source.clone();
        combination.push(operation.clone());

        let combination_result = combination_result(combination, None);
        if max.is_some() && Some(combination_result) >= max {
            continue;
        }
        new_combinations.push(combination.clone());

        if combinations.contains_key(&combination_result)
            && combinations.get(&combination_result).unwrap().len() <= combination.len()
        {
            continue;
        }

        combinations.insert(combination_result, combination.clone());
    }
}

fn collect_combinations(
    operations: &Vec<Rc<dyn Operation>>,
    max: Option<i32>,
    max_size: Option<usize>,
) -> HashMap<i32, Vec<Rc<dyn Operation>>> {
    let mut combinations = operations.into_iter()
        .map(|operation| vec![operation.clone()])
        .map(|combination| (combination_result(&combination.clone(), Some(0)), combination))
        .collect::<HashMap<i32, Vec<Rc<dyn Operation>>>>();

    let mut prev_combinations = combinations.clone();
    let mut i: usize = 1;

    loop {
        let mut new_combinations: HashMap<i32, Vec<Rc<dyn Operation>>> = HashMap::new();

        for (_, combination) in prev_combinations.clone() {
            find_combinations(
                combination.clone(),
                operations,
                &mut new_combinations,
                max,
            );
        }

        let new_real_combinations = new_combinations
            .into_iter()
            .filter(|(k, _)| !combinations.contains_key(k))
            .collect::<HashMap<i32, Vec<Rc<dyn Operation>>>>();

        if new_real_combinations.len() == 0 || Some(i) == max_size {
            break;
        }

        for c in new_real_combinations.clone() {
            combinations.insert(c.clone().0.clone(), c.clone().1.clone());
        }

        i += 1;
        prev_combinations = new_real_combinations;
    }

    combinations.clone()
}

fn print_combinations(combinations: HashMap<i32, Vec<Rc<dyn Operation>>>) {
    let mut ordered = combinations.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    for combination in ordered.iter() {
        println!(
            "{}: {}",
            combination.0,
            combination
                .1
                .iter()
                .map(|operation| operation.to_string())
                .collect::<Vec<_>>()
                .join("")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_combination_result() {
        assert_eq!(
            combination_result(&parse("[5] [*4] [oct]".to_string()), None),
            24
        );
    }

    #[test]
    fn test_find_combinations() {
        let combinations = &mut HashMap::new();
        find_combinations(
            vec![],
            &parse("[5] [*4] [oct]".to_string()),
            combinations,
            None,
        );
        println!(
            "{}",
            combinations
                .iter()
                .map(|combination| combination
                    .1
                    .iter()
                    .map(|operation| operation.to_string())
                    .collect::<Vec<_>>()
                    .join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn test_evaluate_combinations() {
        assert_eq!(combination_result(&vec![parse_operation("[3]")], None), 3);
        assert_eq!(
            combination_result(&vec![parse_operation("[3]"), parse_operation("[3]")], None),
            33
        );

        assert_eq!(combination_result(&vec![parse_operation("[*11]")], None), 0);
        assert_eq!(
            combination_result(&vec![parse_operation("[*11]")], Some(123)),
            1353
        );

        assert_eq!(
            combination_result(&vec![parse_operation("[/7]")], Some(118)),
            16
        );
        assert_eq!(
            combination_result(
                &vec![parse_operation("[/7]"), parse_operation("[/7]")],
                Some(118)
            ),
            2
        );

        assert_eq!(
            combination_result(&vec![parse_operation("[1->8]")], Some(101)),
            808
        );
        assert_eq!(
            combination_result(&vec![parse_operation("[0->8]")], None),
            8
        );
        assert_eq!(
            combination_result(
                &vec![parse_operation("[0->8]"), parse_operation("[0->8]")],
                None
            ),
            8
        );

        assert_eq!(
            combination_result(&vec![parse_operation("[oct]")], Some(123)),
            173
        );
        assert_eq!(
            combination_result(
                &vec![parse_operation("[oct]"), parse_operation("[oct]")],
                Some(123)
            ),
            255
        );

        assert_eq!(
            combination_result(&vec![parse_operation("[bksp]")], Some(1)),
            0
        );
        assert_eq!(
            combination_result(&vec![parse_operation("[bksp]")], Some(26)),
            2
        );
        assert_eq!(
            combination_result(&vec![parse_operation("[bksp]")], None),
            0
        );
    }

    #[test]
    fn part1_example() {
        let combinations = collect_combinations(
            &parse(read_to_string("src/day5/example").unwrap().to_string()),
            None,
            Some(3),
        );

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 4268);
    }

    #[test]
    fn part1() {
        let combinations = collect_combinations(
            &parse(read_to_string("src/day5/input").unwrap().to_string()),
            None,
            Some(3),
        );

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 19411);
    }

    #[test]
    fn part2_example() {
        let combinations = collect_combinations(
            &parse(read_to_string("src/day5/example").unwrap().to_string()),
            Some(10000),
            None
        );

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 35332647);
    }

    #[test]
    fn part2() {
        let combinations = collect_combinations(
            &parse(read_to_string("src/day5/input").unwrap().to_string()),
            Some(10000),
            None
        );

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 40602650);
    }
}
