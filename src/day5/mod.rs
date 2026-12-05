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
    size: Option<usize>,
    max: Option<i32>,
) {
    if Some(0) == size {
        return;
    }

    let mut new_combinations: Vec<Vec<Rc<dyn Operation>>> = vec![];

    for operation in operations {
        let combination = &mut source.clone();
        combination.push(operation.clone());

        let combination_result = combination_result(combination, None);
        if combinations.contains_key(&combination_result) && combinations.get(&combination_result).unwrap().len() <= combination.len() {
            //println!("Skipping combination {}: {}", combination_result, combination.iter().map(|operation| operation.to_string()).collect::<Vec<_>>().join(""));
            continue
        }

        if max.is_some() && Some(combination_result) >= max {
            //println!("Skipping combination {}", combination_result);
            continue;
        }

        new_combinations.push(combination.clone());
        combinations.insert(combination_result, combination.clone());
    }

    for combination in new_combinations {
        find_combinations(
            combination.clone(),
            operations,
            combinations,
            size.map(|s|s - 1),
            max
        );
    }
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
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_combination_result() {
        assert_eq!(combination_result(&parse("[5] [*4] [oct]".to_string()), None), 24);
    }

    #[test]
    fn test_find_combinations() {
        let combinations = &mut HashMap::new();
        find_combinations(vec![], &parse("[5] [*4] [oct]".to_string()), combinations, Some(2), None);
        println!(
            "{}",
            combinations
                .iter()
                .map(|combination| combination.1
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
        let combinations = &mut HashMap::new();
            find_combinations(vec![], &parse("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()), combinations, Some(3), None);
        println!(
            "{}",
            combinations
                .iter()
                .map(|combination| combination.1
                    .iter()
                    .map(|operation| operation.to_string())
                    .collect::<Vec<_>>()
                    .join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        );

        assert_eq!(combinations.len(), 259);
    }

    #[test]
    fn test_evaluate_combinations() {
        assert_eq!(combination_result(&vec![parse_operation("[3]")], None), 3);
        assert_eq!(combination_result(&vec![parse_operation("[3]"), parse_operation("[3]")], None), 33);

        assert_eq!(combination_result(&vec![parse_operation("[*11]")], None), 0);
        assert_eq!(combination_result(&vec![parse_operation("[*11]")], Some(123)), 1353);

        assert_eq!(combination_result(&vec![parse_operation("[/7]")], Some(118)), 16);
        assert_eq!(combination_result(&vec![parse_operation("[/7]"), parse_operation("[/7]")], Some(118)), 2);

        assert_eq!(combination_result(&vec![parse_operation("[1->8]")], Some(101)), 808);
        assert_eq!(combination_result(&vec![parse_operation("[0->8]")], None), 8);
        assert_eq!(combination_result(&vec![parse_operation("[0->8]"), parse_operation("[0->8]")], None), 8);

        assert_eq!(combination_result(&vec![parse_operation("[oct]")], Some(123)), 173);
        assert_eq!(combination_result(&vec![parse_operation("[oct]"), parse_operation("[oct]")], Some(123)), 255);

        assert_eq!(combination_result(&vec![parse_operation("[bksp]")], Some(1)), 0);
        assert_eq!(combination_result(&vec![parse_operation("[bksp]")], Some(26)), 2);
        assert_eq!(combination_result(&vec![parse_operation("[bksp]")], None), 0);
    }

    #[test]
    fn part1_example() {
        let combinations = &mut HashMap::new();
        find_combinations(vec![], &parse(read_to_string("src/day5/example").unwrap().to_string()), combinations, Some(3), None);

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 4268);
    }

    #[test]
    fn part1() {
        let combinations = &mut HashMap::new();
        find_combinations(vec![], &parse(read_to_string("src/day5/input").unwrap().to_string()), combinations, Some(3), None);

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 19411);
    }

    #[test]
    fn part2_example() {
        let combinations = &mut HashMap::new();
        find_combinations(vec![], &parse(read_to_string("src/day5/example").unwrap().to_string()), combinations, Some(100), Some(10000));

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 35332647);
    }

    #[test]
    fn part2() {
        let combinations = &mut HashMap::new();
        find_combinations(vec![], &parse(read_to_string("src/day5/input").unwrap().to_string()), combinations, Some(100), Some(10000));

        print_combinations(combinations.clone());

        assert_eq!(combinations.keys().sum::<i32>(), 40602650);
    }
}
