mod bfs;

use crate::day6::bfs::bfs;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Debug, Eq)]
struct Connection {
    a: usize,
    b: usize,
}

impl Connection {
    fn has(&self, vertex: usize) -> bool {
        self.a == vertex || self.b == vertex
    }

    fn has_any(&self, vertices: &[usize]) -> bool {
        vertices.iter().any(|&vertex| self.has(vertex))
    }
}

impl PartialEq for Connection {
    fn eq(&self, other: &Self) -> bool {
        (self.a == other.a && self.b == other.b) || (self.a == other.b && self.b == other.a)
    }
}

impl Hash for Connection {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.a.min(self.b).hash(state);
        self.a.max(self.b).hash(state);
    }
}

fn parse(input: String) -> HashSet<Connection> {
    let regex = Regex::new(r"(?m)^(\d+)-((?:\d+,?)+)$").unwrap();
    regex
        .captures_iter(input.as_str())
        .map(|c| c.extract::<2>())
        .map(|(_, [source, targets])| {
            (
                source.parse().unwrap(),
                targets.split(',').map(|target| target.parse().unwrap()),
            )
        })
        .map(|(source, targets)| targets.map(move |target| (source, target)))
        .flatten()
        .map(|(source, target)| Connection {
            a: source,
            b: target,
        })
        .collect()
}

fn count_connections(connections: &HashSet<Connection>) -> HashMap<usize, usize> {
    let mut counts = HashMap::new();

    for connection in connections {
        counts
            .entry(connection.a)
            .and_modify(|count| *count += 1)
            .or_insert(1);
        counts
            .entry(connection.b)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    counts
}

fn find_corners(connections: &HashSet<Connection>) -> Vec<usize> {
    count_connections(connections)
        .into_iter()
        .filter(|&item| item.1 == 2)
        .map(|item| item.0)
        .collect::<Vec<_>>()
}

fn find_middle(connections: &HashSet<Connection>) -> Option<usize> {
    let mut merged_distances: HashMap<usize, (usize, usize, usize, usize)> = HashMap::new();
    for (i, distances) in find_corners(&connections)
        .into_iter()
        .map(|corner| bfs(&connections, corner))
        .enumerate()
    {
        for (vertex, distance) in distances {
            let entry = merged_distances.entry(vertex).or_insert((0, 0, 0, 0));

            match i {
                0 => entry.0 = distance,
                1 => entry.1 = distance,
                2 => entry.2 = distance,
                3 => entry.3 = distance,
                _ => panic!("Invalid index {}", i),
            };
        }
    }

    merged_distances
        .into_iter()
        .filter(|(_, (d0, d1, d2, d3))| d0 == d1 && d2 == d3 && d1 == d2)
        .map(|(vertex, _)| vertex)
        .reduce(|a, _| a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        let graph = parse(read_to_string("src/day6/input").unwrap().to_string());

        assert_eq!(find_corners(&graph).len(), 4);
    }

    #[test]
    fn part1_example() {
        let graph = parse(read_to_string("src/day6/example").unwrap().to_string());

        assert_eq!(find_middle(&graph), Some(6))
    }

    #[test]
    fn part1() {
        let graph = parse(read_to_string("src/day6/input").unwrap().to_string());

        assert_eq!(find_middle(&graph), Some(1655))
    }

    #[test]
    fn part2_example() {
        let graph = parse(read_to_string("src/day6/example").unwrap().to_string());
    }
}
