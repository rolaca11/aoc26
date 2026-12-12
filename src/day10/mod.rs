use ndarray::{Array2, Axis};
use std::cmp::PartialEq;
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};

type Position = (usize, usize);

#[derive(Debug, PartialEq, Eq)]
enum Tile {
    Path,
    Robot,
    Crystal,
    Shelter,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Path,
            '@' => Tile::Robot,
            '#' => Tile::Crystal,
            'S' => Tile::Shelter,
            _ => panic!("Unknown tile: {}", c),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Path => write!(f, "{}", '.'),
            Tile::Robot => write!(f, "{}", '@'),
            Tile::Crystal => write!(f, "{}", '#'),
            Tile::Shelter => write!(f, "{}", 'S'),
        }
    }
}

#[derive(Debug)]
struct Region {
    tiles: Array2<Tile>,
}

impl Display for Region {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for row in self.tiles.axis_iter(Axis(0)) {
            for tile in row.iter() {
                write!(f, "{}", tile)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl Region {
    fn parse(input: String) -> Region {
        let lines: Vec<&str> = input.lines().collect();
        let row_count = lines.len();
        let column_count = lines[0].chars().count();
        let data: Vec<_> = lines
            .into_iter()
            .flat_map(str::chars)
            .map(Tile::from)
            .collect();

        let tiles = Array2::from_shape_vec((row_count, column_count), data).unwrap();

        Region { tiles }
    }

    fn find_path(
        &self,
        start: Position,
        goal: Position,
        heuristic: impl Fn(Position, Position) -> Option<usize>,
    ) -> Option<Vec<Position>> {
        let mut visited = HashSet::from([start]);
        let mut from = HashMap::new();

        let mut g_score = HashMap::from([(start, 0)]);
        let mut f_score = HashMap::from([(
            start,
            heuristic(start, goal).expect("start should have heuristic"),
        )]);

        while !visited.is_empty() {
            let current = *f_score
                .iter()
                .filter(|(pos, _)| visited.contains(pos))
                .min_by(|&(_, &a), &(_, &b)| a.cmp(&b))
                .unwrap()
                .0;

            if current == goal {
                let mut reconstructed_path = vec![goal];
                let mut current = goal;
                while from.contains_key(&current) {
                    current = *from.get(&current).unwrap();
                    reconstructed_path.push(current);
                }

                return Some(reconstructed_path);
            }

            visited.remove(&current);
            for neighbor in self.neighbors(current) {
                let Some(cost) = self.cost(neighbor) else {
                    continue;
                };

                let new_g_score = g_score[&current] + cost;
                if g_score.get(&neighbor).unwrap_or(&usize::MAX) > &new_g_score {
                    let Some(heuristic) = heuristic(neighbor, goal) else {
                        continue;
                    };

                    from.insert(neighbor, current);
                    g_score.insert(neighbor, new_g_score);
                    f_score.insert(neighbor, new_g_score + heuristic);
                    visited.insert(neighbor);
                }
            }
        }

        None
    }

    fn neighbors(&self, position: Position) -> Vec<Position> {
        [
            (position.0.checked_add_signed(1), Some(position.1)),
            (position.0.checked_add_signed(-1), Some(position.1)),
            (Some(position.0), position.1.checked_add_signed(1)),
            (Some(position.0), position.1.checked_add_signed(-1)),
        ]
        .iter()
        .filter_map(|(x, y)| (x.is_some() || y.is_some()).then_some((x.unwrap(), y.unwrap())))
        .collect()
    }

    fn cost(&self, to: Position) -> Option<usize> {
        self.tiles.get(to).and_then(|tile| match tile {
            Tile::Path | Tile::Robot | Tile::Shelter => Some(1),
            _ => None,
        })
    }

    fn find_all_tiles_of(&self, target: &Tile) -> Vec<Position> {
        self.tiles
            .indexed_iter()
            .filter_map(|(pos, tile)| (tile == target).then_some(pos))
            .collect()
    }
}

fn parse(input: String) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|region| Region::parse(region.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        let regions = parse(read_to_string("src/day10/example1").unwrap());

        for region in regions {
            println!("{}", region);
        }
    }

    #[test]
    fn test_find_path() {
        let regions = parse(read_to_string("src/day10/example1").unwrap());

        assert_eq!(
            dbg!(regions[0].find_path((1, 1), (5, 5), |_, _| Some(0))).map(|res| res.len()),
            Some(9)
        );
    }

    #[test]
    fn part1_example1() {
        let regions = parse(read_to_string("src/day10/example1").unwrap());

        assert_eq!(regions.iter().map(|region| {
            let robots = region.find_all_tiles_of(&Tile::Robot);
            let shelters = region.find_all_tiles_of(&Tile::Shelter);

            robots.iter().filter_map(|&robot| {
                shelters
                    .iter()
                    .filter_map(|&shelter| region.find_path(robot, shelter, |_, _| Some(0)))
                    .map(|path| path.len() - 1)
                    .min_by(|a, b| a.cmp(&b))
            }).sum::<usize>()
        }).product::<usize>(), 48384);
    }

    #[test]
    fn part1() {
        let regions = parse(read_to_string("src/day10/input").unwrap());

        assert_eq!(regions.iter().map(|region| {
            let robots = region.find_all_tiles_of(&Tile::Robot);
            let shelters = region.find_all_tiles_of(&Tile::Shelter);

            robots.iter().filter_map(|&robot| {
                shelters
                    .iter()
                    .filter_map(|&shelter| region.find_path(robot, shelter, |_, _| Some(0)))
                    .map(|path| path.len() - 1)
                    .min_by(|a, b| a.cmp(&b))
            }).sum::<usize>()
        }).product::<usize>(), 31054233600);
    }
}
