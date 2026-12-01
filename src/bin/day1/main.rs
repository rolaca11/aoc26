use std::env::args;
use std::fs::{read_to_string};

fn main() {
    let path = args().nth(1).expect("Please give me input");
    let input = read_to_string(path).expect("Something went wrong reading the file");

    let mut ids = input.lines().map(|line| line.parse().expect("parse error"))
        .collect::<Vec<i32>>();

    ids.sort();

    let mut occurrences: Vec<(usize, i32)> = ids.chunk_by(|a, b| a == b)
        .map(|items| (items.iter().count(), items[0]))
        .collect();

    occurrences.sort_by(|a, b| a.0.cmp(&b.0));

    println!("{}", occurrences.iter().rev().take(3).map(|x| x.1).product::<i32>());

    ()
}
