use crate::day9::Direction::{Bottom, Left, Right, Top};
use ndarray::{Array2, Axis, Ix};
use std::fmt::{Display, Formatter};
use std::ops::Neg;

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
enum Direction {
    Left,
    Right,
    Top,
    Bottom,
}

impl Direction {
    fn diff(&self) -> (isize, isize) {
        match self {
            Left => (-1, 0),
            Right => (1, 0),
            Top => (0, -1),
            Bottom => (0, 1),
        }
    }
}

impl Neg for Direction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Left => Right,
            Right => Left,
            Top => Bottom,
            Bottom => Top,
        }
    }
}

#[derive(Eq, Copy, Clone, Debug)]
enum PcbTileType {
    Obstruction,
    DamagedTrace,
    Trace([Direction; 2]),
}

impl PcbTileType {
    fn cost(&self) -> usize {
        match self {
            PcbTileType::Obstruction => 0,
            PcbTileType::DamagedTrace => 0,
            PcbTileType::Trace(directions) => match directions {
                [Left, Right] | [Right, Left] => 3,
                [Top, Bottom] | [Bottom, Top] => 2,
                [Bottom, Right] | [Right, Bottom] => 5,
                [Bottom, Left] | [Left, Bottom] => 7,
                [Top, Right] | [Right, Top] => 11,
                [Top, Left] | [Left, Top] => 13,
                _ => panic!("Invalid directions"),
            },
        }
    }
}

impl PartialEq for PcbTileType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (PcbTileType::Obstruction, PcbTileType::Obstruction)
            | (PcbTileType::DamagedTrace, PcbTileType::DamagedTrace) => true,
            (PcbTileType::Trace([a, b]), PcbTileType::Trace([c, d])) => {
                (a == c && b == d) || (a == d && b == c)
            }
            _ => false,
        }
    }
}

#[derive(Eq, Copy, Clone, Debug)]
struct PcbTile {
    tile_type: PcbTileType,
}

impl PartialEq for PcbTile {
    fn eq(&self, other: &Self) -> bool {
        self.tile_type == other.tile_type
    }
}

impl From<char> for PcbTile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self {
                tile_type: PcbTileType::Obstruction,
            },
            '.' => Self {
                tile_type: PcbTileType::DamagedTrace,
            },
            '-' => Self {
                tile_type: PcbTileType::Trace([Left, Right]),
            },
            '|' => Self {
                tile_type: PcbTileType::Trace([Top, Bottom]),
            },
            'F' => Self {
                tile_type: PcbTileType::Trace([Bottom, Right]),
            },
            'J' => Self {
                tile_type: PcbTileType::Trace([Left, Top]),
            },
            'L' => Self {
                tile_type: PcbTileType::Trace([Top, Right]),
            },
            '7' => Self {
                tile_type: PcbTileType::Trace([Left, Bottom]),
            },
            _ => panic!("Invalid char: {}", value),
        }
    }
}

#[derive(PartialEq, Eq, Clone, Debug)]
struct Pcb {
    tiles: Array2<PcbTile>,
}

impl Display for PcbTileType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        use Direction::*;

        write!(
            f,
            "{}",
            match self {
                PcbTileType::Obstruction => "#",
                PcbTileType::DamagedTrace => ".",
                PcbTileType::Trace(directions) => match directions {
                    [Left, Right] | [Right, Left] => "─",
                    [Top, Bottom] | [Bottom, Top] => "│",
                    [Bottom, Right] | [Right, Bottom] => "┌",
                    [Bottom, Left] | [Left, Bottom] => "┐",
                    [Top, Right] | [Right, Top] => "└",
                    [Top, Left] | [Left, Top] => "┘",
                    _ => panic!("Invalid directions"),
                },
            }
        )
    }
}

impl Display for PcbTile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.tile_type.fmt(f)
    }
}

impl Pcb {
    fn possible_connections_of(&self, (x, y): (usize, usize)) -> Vec<Direction> {
        if let Some(result) = match self.tiles[(x, y)].tile_type {
            PcbTileType::Obstruction => Some(vec![]),
            PcbTileType::DamagedTrace => None,
            PcbTileType::Trace(directions) => Some(Vec::from(directions)),
        } {
            return result;
        }

        let connections = self.required_connections_of((x, y));
        if connections.len() == 2 {
            return connections;
        }

        [Top, Bottom, Left, Right]
            .into_iter()
            .filter(|&direction| self.can_connect_to_neighbor((x, y), direction))
            .collect()
    }

    fn required_connections_of(&self, (x, y): (usize, usize)) -> Vec<Direction> {
        [Top, Bottom, Left, Right]
            .into_iter()
            .filter(|&direction| self.can_connect_to_neighbor((x, y), direction))
            .filter_map(|direction| {
                self.neighbor((x, y), direction)
                    .map(|tile| (direction, tile))
            })
            .filter_map(|(direction, (tile, _))| {
                matches!(tile.tile_type, PcbTileType::Trace(_)).then(|| direction)
            })
            .collect()
    }

    fn can_connect_to_neighbor(&self, (x, y): (usize, usize), direction: Direction) -> bool {
        if let Some((top, _)) = self.neighbor((x, y), direction) {
            if matches!(top.tile_type, PcbTileType::DamagedTrace) {
                return true;
            }

            if matches!(top.tile_type, PcbTileType::Trace(directions) if directions.contains(&-direction))
            {
                return true;
            }
        }

        false
    }

    fn direction_causes_circle(&self, pos: (usize, usize), direction: Direction) -> bool {
        let required_connections = self.required_connections_of(pos);
        if required_connections.len() != 1 {
            return false;
        }

        let required_connection = required_connections[0];

        self.find_other_end_of_wires(pos, required_connection)
            == self.neighbor(pos, direction).unwrap().1
    }

    fn find_other_end_of_wires(&self, pos: (usize, usize), from: Direction) -> (usize, usize) {
        let mut pos = pos;
        let mut from = from;

        loop {
            let (tile, new_pos) = self.neighbor(pos, from).unwrap();
            match tile.tile_type {
                PcbTileType::Trace(directions) => {
                    from = directions
                        .into_iter()
                        .find(|&direction| direction != -from)
                        .unwrap();
                    pos = new_pos;
                }
                _ => return new_pos,
            }
        }
    }

    fn neighbor(
        &self,
        (x, y): (usize, usize),
        direction: Direction,
    ) -> Option<(&PcbTile, (usize, usize))> {
        let nx = x.checked_add_signed(direction.diff().0)?;
        let ny = y.checked_add_signed(direction.diff().1)?;
        self.tiles.get((nx, ny)).map(|tile| (tile, (nx, ny)))
    }

    fn repair_traces(&mut self) -> Vec<(Ix, Ix)> {
        let repairs: Vec<_> = self
            .tiles
            .indexed_iter()
            .filter(|(_, tile)| tile.tile_type == PcbTileType::DamagedTrace)
            .filter_map(|(pos, _)| {
                self.possible_connections_of(pos)
                    .as_array()
                    .copied()
                    .map(|dirs| (pos, dirs))
            })
            .collect();

        for (pos, dirs) in repairs.clone() {
            self.tiles[pos].tile_type = PcbTileType::Trace(dirs);
        }

        repairs.iter().map(|(pos, _)| *pos).collect()
    }

    fn repair_all_traces(&mut self) {
        loop {
            if self.repair_traces().len() == 0 {
                break;
            };
        }
    }

    fn deduce_trace(&self, pos: (usize, usize)) -> Option<PcbTile> {
        let possible_connections = self.possible_connections_of(pos)
            .into_iter()
            .filter(|&dir| !self.direction_causes_circle(pos, dir))
            .collect::<Vec<_>>()
            .as_array()
            .copied()
            .map(|dirs| dirs);

        if let Some(dirs) = possible_connections {
            return Some(PcbTile {
                tile_type: PcbTileType::Trace(dirs),
            });
        }

        None
    }

    fn deduce_traces(&mut self) -> Vec<(Ix, Ix)> {
        let deductions: Vec<_> = self
            .tiles
            .indexed_iter()
            .filter(|(_, tile)| matches!(tile.tile_type, PcbTileType::DamagedTrace))
            .filter_map(|(pos, _)| self.deduce_trace(pos).map(|tile| (pos, tile)))
            .collect();

        for (pos, tile) in deductions.clone() {
            self.tiles[pos] = tile;
        }

        deductions.iter().map(|(pos, _)| *pos).collect()
    }

    fn deduce_all_traces(&mut self) {
        loop {
            if self.deduce_traces().len() == 0 {
                break;
            };
        }
    }

    fn manufacture_time(&self) -> usize {
        self.tiles
            .indexed_iter()
            .map(|((x, y), tile)| tile.tile_type.cost() * (1 + y + 1000 * x))
            .sum()
    }
}

impl Display for Pcb {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.tiles
                .map_axis(Axis(0), |row| {
                    row.iter()
                        .map(|tile| format!("{}", tile))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .into_iter()
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

fn parse(input: &str) -> Pcb {
    let lines: Vec<&str> = input.lines().collect();
    let rows = lines.len();
    let cols = lines.first().map_or(0, |line| line.chars().count());
    let tiles = lines
        .into_iter()
        .flat_map(|line| line.chars().map(PcbTile::from))
        .collect();

    Pcb {
        tiles: Array2::from_shape_vec((rows, cols), tiles)
            .unwrap()
            .reversed_axes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::read_to_string;

    #[test]
    fn test_can_connect_to_neighbor() {
        assert_eq!(
            parse("...").possible_connections_of((1, 0)),
            vec![Left, Right]
        );
        assert_eq!(parse("..#").possible_connections_of((1, 0)), vec![Left]);
        assert_eq!(parse("..F").possible_connections_of((1, 0)), vec![Left]);
        assert_eq!(
            parse("..-").possible_connections_of((1, 0)),
            vec![Left, Right]
        );
        assert_eq!(
            parse("...\n...\n...").possible_connections_of((1, 1)),
            vec![Top, Bottom, Left, Right]
        );
        assert_eq!(
            parse(".#.\n...\n...").possible_connections_of((1, 1)),
            vec![Bottom, Left, Right]
        );
        assert_eq!(
            parse(".|.\n...").possible_connections_of((1, 1)),
            vec![Top, Left, Right]
        );
    }

    #[test]
    fn test_repair_example1() {
        let reference_pcb = parse(read_to_string("src/day9/reference1").unwrap().as_str());
        let mut pcb = parse(read_to_string("src/day9/example1").unwrap().as_str());
        pcb.repair_all_traces();

        println!("{}", pcb);

        assert_eq!(pcb, reference_pcb);
    }

    #[test]
    fn test_repair_example2() {
        let reference_pcb = parse(read_to_string("src/day9/reference2").unwrap().as_str());
        let mut pcb = parse(read_to_string("src/day9/example2").unwrap().as_str());
        pcb.repair_all_traces();

        assert_eq!(pcb, reference_pcb);
    }

    #[test]
    fn part1_example1() {
        let mut pcb = parse(read_to_string("src/day9/example1").unwrap().as_str());
        pcb.repair_all_traces();

        assert_eq!(pcb.manufacture_time(), 290521);
    }

    #[test]
    fn part1_example2() {
        let reference_pcb = parse(read_to_string("src/day9/reference2").unwrap().as_str());
        let mut pcb = parse(read_to_string("src/day9/example2").unwrap().as_str());
        pcb.repair_all_traces();

        assert_eq!(reference_pcb.manufacture_time(), 1853455);
        assert_eq!(pcb.manufacture_time(), 1853455);
    }

    #[test]
    fn part1_example3() {
        let pcb = parse(read_to_string("src/day9/example3").unwrap().as_str());

        assert_eq!(pcb.manufacture_time(), 50104);
    }

    #[test]
    fn part1_example4() {
        let pcb = parse(read_to_string("src/day9/example4").unwrap().as_str());

        assert_eq!(pcb.manufacture_time(), 26338);
    }

    #[test]
    fn part1() {
        let mut pcb = parse(read_to_string("src/day9/input").unwrap().as_str());
        pcb.repair_all_traces();

        assert_eq!(pcb.manufacture_time(), 7976009703);
    }

    #[test]
    fn test_find_other_end_of_wires() {
        let pcb = parse(read_to_string("src/day9/reference1").unwrap().as_str());

        assert_eq!(pcb.find_other_end_of_wires((1, 1), Left), (2, 1));
    }

    #[test]
    fn test_direction_causes_circle() {
        let pcb = parse(read_to_string("src/day9/reference1").unwrap().as_str());

        assert!(pcb.direction_causes_circle((1, 1), Right));
    }

    #[test]
    fn test_deduce_trace() {
        let pcb = parse(read_to_string("src/day9/reference1").unwrap().as_str());

        assert_eq!(pcb.deduce_trace((1, 1)), Some(PcbTile {
            tile_type: PcbTileType::Trace([Bottom, Left])
        }));
    }

    #[test]
    fn part2_example1() {
        let mut pcb = parse(read_to_string("src/day9/example1").unwrap().as_str());
        pcb.deduce_all_traces();

        assert_eq!(pcb.manufacture_time(), 662985);
    }

    #[test]
    fn part2_example2() {
        let mut pcb = parse(read_to_string("src/day9/example2").unwrap().as_str());
        pcb.deduce_all_traces();

        assert_eq!(pcb.manufacture_time(), 2663193);
    }

    #[test]
    fn part2() {
        let mut pcb = parse(read_to_string("src/day9/input").unwrap().as_str());
        pcb.deduce_all_traces();

        assert_eq!(pcb.manufacture_time(), 8752893467);
    }
}
