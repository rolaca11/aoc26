mod bfs;

use crate::day6::bfs::bfs;
use ndarray::Array2;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Debug, Eq)]
struct Connection {
    a: usize,
    b: usize,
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
    let mut merged_distances = HashMap::new();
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

fn place_nodes(connections: &HashSet<Connection>) -> Array2<usize> {
    let corners = find_corners(&connections);

    let top_left_corner: usize = corners.clone().into_iter().reduce(|a, _| a).unwrap();
    let top_left_distances = bfs(&connections, top_left_corner);

    let top_right_corner = top_left_distances
        .clone()
        .into_iter()
        .filter(|(vertex, _)| corners.contains(vertex))
        .filter(|(vertex, _)| vertex != &top_left_corner)
        .reduce(|a, b| if a.1 > b.1 { b } else { a })
        .unwrap()
        .0;
    let top_right_distances = bfs(&connections, top_right_corner);
    let width = *top_left_distances.get(&top_right_corner).unwrap();

    let mut positions = Array2::from_diag_elem((width + 1) as usize, 0);

    top_left_distances
        .iter()
        .map(|(&vertex, tl)| (vertex, (tl, top_right_distances.get(&vertex).unwrap())))
        .map(|(vertex, (tl, tr))| {
            (
                vertex,
                (
                    ((width as isize) + (*tl as isize) - (*tr as isize)) / 2,
                    ((width as isize) - (*tl as isize) - (*tr as isize)) / -2,
                ),
            )
        })
        .for_each(|(vertex, (x, y))| {
            positions[[y as usize, x as usize]] = vertex;
        });

    positions
}

fn potential_coordinates(pos: (isize, isize), distance: (isize, isize)) -> HashSet<(isize, isize)> {
    HashSet::from([
        (pos.0 + distance.0, pos.1 + distance.1),
        (pos.0 + distance.0, pos.1 - distance.1),
        (pos.0 + distance.1, pos.1 - distance.0),
        (pos.0 + distance.1, pos.1 + distance.0),
        (pos.0 - distance.0, pos.1 - distance.1),
        (pos.0 - distance.0, pos.1 + distance.1),
        (pos.0 - distance.1, pos.1 + distance.0),
        (pos.0 - distance.1, pos.1 - distance.0),
    ])
}

fn node_position(grid: &Array2<usize>, vertex: usize) -> (isize, isize) {
    grid.indexed_iter()
        .find_map(|((x, y), v)| (&vertex == v).then_some((x as isize, y as isize)))
        .unwrap()
}

fn subtract_nodes(grid: &Array2<usize>, vertex1: usize, vertex2: usize) -> (isize, isize) {
    let pos1 = node_position(grid, vertex1);
    let pos2 = node_position(grid, vertex2);

    (pos1.0 - pos2.0, pos1.1 - pos2.1)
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
        println!("{}", place_nodes(&graph));
    }

    #[test]
    fn part2() {
        let graph = parse(read_to_string("src/day6/input").unwrap().to_string());
        let grid = place_nodes(&graph);

        println!(
            "1 - 2: {}, {}",
            subtract_nodes(&grid, 1, 2).0,
            subtract_nodes(&grid, 1, 2).1
        );
        println!(
            "1 - 3: {}, {}",
            subtract_nodes(&grid, 1, 3).0,
            subtract_nodes(&grid, 1, 3).1
        );

        let distance_from_1 = subtract_nodes(&grid, 1, 2026);
        let distance_from_2 = subtract_nodes(&grid, 2, 2026);
        let distance_from_3 = subtract_nodes(&grid, 3, 2026);

        let potential_locations1 = potential_coordinates((47, 30), distance_from_1);
        let potential_locations2 = potential_coordinates((29, 59), distance_from_2);
        let potential_locations3 = potential_coordinates((56, 35), distance_from_3);

        let filtered = potential_locations1
            .iter()
            .filter(|&pos| potential_locations2.contains(&pos))
            .filter(|&pos| potential_locations3.contains(&pos))
            .map(|&pos| pos)
            .collect::<Vec<_>>();

        assert_eq!(filtered, [(42, 57)]);
    }
}
