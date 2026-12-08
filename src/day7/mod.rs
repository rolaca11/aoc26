use regex::Regex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::{Add, Div, Sub};
use std::rc::Rc;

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

#[derive(Eq, PartialEq, Debug, Clone)]
enum Location {
    Fixed {
        id: String,
        pos: Coordinate,
    },
    Relative {
        id: String,
        anchor: Rc<RefCell<Option<Self>>>,
        offset: Coordinate,
    },
    Between {
        id: String,
        a: Rc<RefCell<Option<Self>>>,
        b: Rc<RefCell<Option<Self>>>,
    },
}

impl Location {
    fn position(&self) -> Coordinate {
        match self {
            Location::Fixed { pos, .. } => pos.clone(),
            Location::Relative { anchor, offset, .. } => {
                anchor.take().expect("anchort not found").position() + offset.clone()
            }
            Location::Between { a, b, .. } => {
                (a.take().expect("a not found").position()
                    + b.take().expect("b not found").position())
                    / 2
            }
        }
    }

    fn set_position(&mut self, position: Coordinate) {
        match self {
            Location::Fixed { pos, .. } => *pos = position,
            Location::Relative { .. } => {}
            Location::Between { .. } => {}
        }
    }

    fn parse(
        input: String,
        reference: impl Fn(String) -> Rc<RefCell<Option<Self>>>,
    ) -> Option<Self> {
        let regex_fixed = Regex::new(r"^([A-Z]+) is at (\d+),(\d+)$").unwrap();
        let regex_relative =
            Regex::new(r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap();
        let regex_between = Regex::new(r"(?m)^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();

        if let Some(capture) = regex_fixed.captures(input.as_str()) {
            let (_, [id, x, y]) = capture.extract();

            return Some(Location::Fixed {
                id: id.to_string(),
                pos: Coordinate {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                },
            });
        }

        if let Some(capture) = regex_relative.captures(input.as_str()) {
            let (_, [id, dx, dy, anchor]) = capture.extract();

            return Some(Location::Relative {
                id: id.to_string(),
                offset: Coordinate {
                    x: dx.parse().unwrap(),
                    y: dy.parse().unwrap(),
                },
                anchor: reference(anchor.to_string()),
            });
        }

        if let Some(capture) = regex_between.captures(input.as_str()) {
            let (_, [id, a, b]) = capture.extract();

            return Some(Location::Between {
                id: id.to_string(),
                a: reference(a.to_string()),
                b: reference(b.to_string()),
            });
        }

        None
    }
}

type LocationRef = Rc<RefCell<Option<Location>>>;

fn parse(input: String) -> HashMap<String, LocationRef> {
    let mut locations: HashMap<String, (String, LocationRef)> = HashMap::new();

    for line in input.lines() {
        locations
            .entry(line.split(' ').next().unwrap().to_string())
            .or_insert((line.to_string(), Rc::new(RefCell::new(None))));
    }

    for (_, (line, location)) in locations.iter() {
        let Some(instance) = Location::parse(line.clone(), |id| {
            Rc::clone(
                &locations
                    .get(&id)
                    .map(|(_, slot)| Rc::clone(slot))
                    .unwrap_or_else(|| Rc::new(RefCell::new(None))),
            )
        }) else {
            continue;
        };

        location.replace(Some(instance));
    }

    locations
        .into_iter()
        .map(|(id, (_, location))| (id, location))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_parse() {
        let locations = parse(read_to_string("src/day7/example").unwrap());

        println!("{:?}", locations);
    }

    #[test]
    fn part1_example() {
        let locations = parse(read_to_string("src/day7/example").unwrap());

        assert_eq!(
            locations.get("SHOVEL").unwrap().take().unwrap().position(),
            Coordinate::new((10185, 13797))
        );
    }

    #[test]
    fn part1() {
        let locations = parse(read_to_string("src/day7/input").unwrap());

        assert_eq!(
            locations.get("SHOVEL").unwrap().take().unwrap().position(),
            Coordinate::new((10473, 16877))
        );
    }
}
