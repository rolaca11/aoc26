use std::collections::{HashMap, HashSet};
use crate::day6::Connection;

pub fn bfs(connections: &HashSet<Connection>, start: usize) -> HashMap<usize, usize> {
    let mut vertices = HashMap::new();

    vertices.insert(start, 0);

    for distance in 1..connections.len() {
        let to_visit = connections.iter()
            .filter(|&connection|
                vertices.contains_key(&connection.a) || vertices.contains_key(&connection.b)
            )
            .flat_map(|connection| [connection.a, connection.b])
            .filter(|vertex| !vertices.contains_key(vertex))
            .collect::<Vec<_>>();

        if to_visit.len() == 0 {
            break;
        }

        for v in to_visit {
            vertices.insert(v, distance);
        }
    }

    vertices
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;
    use crate::day6::parse;
    use super::*;

    #[test]
    fn test_bfs() {
        let graph = parse(read_to_string("src/day6/example").unwrap().to_string());

        for result in bfs(&graph, 1).iter().collect::<Vec<(&usize, &usize)>>() {
            println!("{:?}", result)
        }
    }
}