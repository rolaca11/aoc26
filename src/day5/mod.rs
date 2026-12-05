use std::collections::HashMap;
use crate::day5::operations::*;
use std::rc::Rc;

mod operations;

fn parse(input: String) -> Vec<Rc<dyn Operation>> {
    input.split(' ').map(parse_operation).collect()
}

fn combination_result(operations: Vec<Rc<dyn Operation>>, initial: Option<i32>) -> i32 {
    let mut result: i32 = initial.unwrap_or(0);

    for operation in operations {
        result = operation.execute(result);
    }

    result
}

fn find_combinations(
    source: Vec<Rc<dyn Operation>>,
    operations: Vec<Rc<dyn Operation>>,
    size: usize,
) -> Vec<Vec<Rc<dyn Operation>>> {
    if size == 0 {
        return vec![];
    }

    let mut new_combinations: Vec<Vec<Rc<dyn Operation>>> = vec![];

    for operation in operations.clone() {
        let mut combination = source.clone();
        combination.push(operation);

        new_combinations.push(combination.clone());
        new_combinations.append(&mut find_combinations(
            combination,
            operations.clone(),
            size - 1,
        ));
    }

    new_combinations
}

fn evaluate_combinations(combinations: Vec<Vec<Rc<dyn Operation>>>) -> HashMap<i32, Vec<Rc<dyn Operation>>> {
    let mut evaluated: Vec<_> = combinations.into_iter().map(|combination| (combination_result(combination.clone(), None), combination)).collect();
    evaluated.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

    evaluated.into_iter().collect()
}

fn print_combinations(combinations: HashMap<i32, Vec<Rc<dyn Operation>>>) {
    let mut ordered = combinations.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    for combination in ordered.iter() {
        println!("{}: {}", combination.0, combination.1.iter().map(|operation| operation.to_string()).collect::<Vec<_>>().join(""));
    };
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;
    use super::*;

    #[test]
    fn test_combination_result() {
        assert_eq!(combination_result(parse("[5] [*4] [oct]".to_string()), None), 24);
    }

    #[test]
    fn test_find_combinations() {
        let combinations = find_combinations(vec![], parse("[5] [*4] [oct]".to_string()), 2);
        println!(
            "{}",
            combinations
                .iter()
                .map(|combination| combination
                    .iter()
                    .map(|operation| operation.to_string())
                    .collect::<Vec<_>>()
                    .join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn test_find_combinations_example() {
        let combinations = find_combinations(vec![], parse("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()), 3);
        println!(
            "{}",
            combinations
                .iter()
                .map(|combination| combination
                    .iter()
                    .map(|operation| operation.to_string())
                    .collect::<Vec<_>>()
                    .join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        );

        assert_eq!(combinations.len(), 258);
    }

    #[test]
    fn test_evaluate_combinations() {
        assert_eq!(combination_result(vec![parse_operation("[3]")], None), 3);
        assert_eq!(combination_result(vec![parse_operation("[3]"), parse_operation("[3]")], None), 33);

        assert_eq!(combination_result(vec![parse_operation("[*11]")], None), 0);
        assert_eq!(combination_result(vec![parse_operation("[*11]")], Some(123)), 1353);

        assert_eq!(combination_result(vec![parse_operation("[/7]")], Some(118)), 16);
        assert_eq!(combination_result(vec![parse_operation("[/7]"), parse_operation("[/7]")], Some(118)), 2);

        assert_eq!(combination_result(vec![parse_operation("[1->8]")], Some(101)), 808);
        assert_eq!(combination_result(vec![parse_operation("[0->8]")], None), 8);
        assert_eq!(combination_result(vec![parse_operation("[0->8]"), parse_operation("[0->8]")], None), 8);

        assert_eq!(combination_result(vec![parse_operation("[oct]")], Some(123)), 173);
        assert_eq!(combination_result(vec![parse_operation("[oct]"), parse_operation("[oct]")], Some(123)), 255);

        assert_eq!(combination_result(vec![parse_operation("[bksp]")], Some(1)), 0);
        assert_eq!(combination_result(vec![parse_operation("[bksp]")], Some(26)), 2);
        assert_eq!(combination_result(vec![parse_operation("[bksp]")], None), 0);
    }

    #[test]
    fn part1_example() {
        let combinations = evaluate_combinations(find_combinations(vec![], parse(read_to_string("src/day5/example").unwrap().to_string()), 3));

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 4268);
    }

    #[test]
    fn part1() {
        let combinations = evaluate_combinations(find_combinations(vec![], parse(read_to_string("src/day5/input").unwrap().to_string()), 3));

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 19411); // 29486 too high
    }
}
