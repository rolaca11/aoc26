use regex::Regex;
use std::fmt::{Display, Formatter};
use std::iter::Sum;
use std::ops::{Add, Div, Sub};

#[derive(Debug)]
struct LocationStore {
    locations: Vec<Location>,
}

impl LocationStore {
    fn find_route_to_position<'a>(
        &'a self,
        start_location: &'a Location,
        visited: &Vec<&'a Location>,
    ) -> Vec<(&'a Location, &'a Location)> {
        let mut visited_locations = Vec::new();
        let mut visited_connections = Vec::new();

        visited_locations.push(start_location);

        loop {
            let to_visit = self
                .locations
                .iter()
                .filter(|&loc| !visited.contains(&loc))
                .filter(|&loc| !visited_locations.contains(&loc))
                .filter_map(|loc| {
                    visited_locations
                        .iter()
                        .find(|&visited| visited.references().contains(loc.id()))
                        .map(|&from| (from, loc))
                })
                .collect::<Vec<_>>();

            if to_visit.is_empty() {
                break;
            }

            visited_locations.extend(to_visit.clone().into_iter().map(|(_, loc)| loc));
            visited_connections.extend(to_visit);
        }

        for location in visited_locations {
            println!("{}", location);

            for (_, to) in visited_connections
                .clone()
                .iter()
                .filter(|&&(from, _)| from == location)
            {
                println!("\t{}", to);
            }
        }

        dbg!(visited_connections)
    }

    fn position(&self, target: &String, visited: &Vec<&Location>) -> Option<Coordinate> {
        dbg!(target, visited);

        if let Some(direct) = self
            .locations
            .iter()
            .filter(|&loc| !visited.contains(&loc))
            .filter(|&loc| loc.id() == target)
            .map(|loc| loc.position(&self.find_route_to_position(loc, visited), self, visited))
            .find_map(|position| position.ok())
        {
            return Some(direct);
        }

        if let Some(backwards) = self
            .locations
            .iter()
            .filter(|&loc| !visited.contains(&loc))
            .filter(|&loc| loc.references().contains(target))
            .find_map(|loc| loc.position(&self.find_route_to_position(dbg!(loc), visited), self, visited).ok())
        {
            panic!("Can't do backwards yet {:?}", backwards);
        }

        dbg!("Can't find way to determine position", target);
        None
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Coordinate {
    x: i32,
    y: i32,
}

impl Coordinate {
    fn new(xy: (i32, i32)) -> Self {
        Self { x: xy.0, y: xy.1 }
    }
}

impl Add for Coordinate {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Coordinate {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Div<i32> for Coordinate {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Sum<Coordinate> for Coordinate {
    fn sum<I: Iterator<Item = Coordinate>>(iter: I) -> Self {
        iter.fold(Coordinate { x: 0, y: 0 }, |a, b| a + b)
    }
}

impl Display for Location {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Location::Fixed { id, pos } => write!(f, "{} is at {},{}", id, pos.x, pos.y),
            Location::Relative { id, offset, anchor } => {
                write!(f, "{} is {},{} from {}", id, offset.x, offset.y, anchor)
            }
            Location::Between { id, a, b } => write!(f, "{} is between {} and {}", id, a, b),
        }
    }
}

#[derive(Eq, PartialEq, Hash, Debug, Clone)]
enum Location {
    Fixed {
        id: String,
        pos: Coordinate,
    },
    Relative {
        id: String,
        anchor: String,
        offset: Coordinate,
    },
    Between {
        id: String,
        a: String,
        b: String,
    },
}

impl Location {
    fn position<'a>(
        &'a self,
        connections: &Vec<(&'a Location, &'a Location)>,
        store: &LocationStore,
        visited: &Vec<&'a Location>,
    ) -> Result<Coordinate, &'a Location> {
        let visited = &visited.iter().copied().chain([self]).collect();
        match self {
            Location::Fixed { pos, .. } => dbg!(Ok(pos.clone())),
            Location::Relative { anchor, offset, .. } => {
                let anchor =
                    match connections
                        .iter()
                        .find(|(from, _)| *from == self)
                        .map(|(_, to)| {
                            to.position(
                                connections,
                                store,
                                visited,
                            )
                        }) {
                        Some(to) => to?,
                        None => store.position(anchor, visited)
                            .or_else(|| store.position(self.id(), visited))
                            .ok_or(self)?,
                    };

                dbg!(Ok(anchor + *offset))
            }
            Location::Between { .. } => {
                let conns = connections
                    .iter()
                    .filter(|(from, _)| *from == self)
                    .map(|(_, to)| {
                        to.position(connections, store, visited)
                            .or_else(|err| store.position(to.id(), visited).ok_or(err))
                    })
                    .collect::<Vec<_>>();

                if conns.len() != 2 {
                    if let Some(retry) = store.position(self.id(), visited) {
                        return Ok(retry);
                    }

                    return Err(self);
                }

                dbg!(Ok(
                    conns.clone().into_iter().sum::<Result<Coordinate, _>>()? / conns.len() as i32
                ))
            }
        }
    }

    fn id(&self) -> &String {
        match self {
            Location::Fixed { id, .. } => id,
            Location::Relative { id, .. } => id,
            Location::Between { id, .. } => id,
        }
    }

    fn references(&self) -> Vec<String> {
        match self {
            Location::Fixed { .. } => vec![],
            Location::Relative { anchor, .. } => vec![anchor.clone()],
            Location::Between { a, b, .. } => vec![a.clone(), b.clone()],
        }
    }

    fn parse(input: &str) -> Self {
        let regex_fixed = Regex::new(r"^([A-Z]+) is at (\d+),(\d+)$").unwrap();
        let regex_relative =
            Regex::new(r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap();
        let regex_between = Regex::new(r"(?m)^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();

        if let Some(capture) = regex_fixed.captures(input) {
            let (_, [id, x, y]) = capture.extract();

            return Location::Fixed {
                id: id.to_string(),
                pos: Coordinate {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                },
            };
        }

        if let Some(capture) = regex_relative.captures(input) {
            let (_, [id, dx, dy, anchor]) = capture.extract();

            return Location::Relative {
                id: id.to_string(),
                offset: Coordinate {
                    x: dx.parse().unwrap(),
                    y: dy.parse().unwrap(),
                },
                anchor: anchor.to_string(),
            };
        }

        if let Some(capture) = regex_between.captures(input) {
            let (_, [id, a, b]) = capture.extract();

            return Location::Between {
                id: id.to_string(),
                a: a.to_string(),
                b: b.to_string(),
            };
        }

        panic!("Invalid input format");
    }
}

fn parse(input: String) -> LocationStore {
    LocationStore {
        locations: input.lines().map(Location::parse).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        let store = parse(read_to_string("src/day7/example").unwrap());

        println!("{:?}", store);
    }

    #[test]
    fn part1_example() {
        let store = parse(read_to_string("src/day7/example").unwrap());

        assert_eq!(
            store.position(&"SHOVEL".to_string(), &vec![]),
            Some(Coordinate::new((10185, 13797)))
        );
    }

    #[test]
    fn part1() {
        let store = parse(read_to_string("src/day7/input").unwrap());

        assert_eq!(
            store.position(&"SHOVEL".to_string(), &vec![]),
            Some(Coordinate::new((10473, 16877)))
        );
    }

    #[test]
    fn part2_example() {
        let store = parse(read_to_string("src/day7/example").unwrap());

        assert_eq!(
            store.position(&"X".to_string(), &vec![]),
            Some(Coordinate::new((280, 171)))
        );
    }

    #[test]
    fn part2() {
        let store = parse(read_to_string("src/day7/input").unwrap());

        assert_eq!(
            store.position(&"X".to_string(), &vec![]),
            Some(Coordinate::new((10473, 16877)))
        );
    }
}
