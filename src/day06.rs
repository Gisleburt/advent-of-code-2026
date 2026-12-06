use crate::solution::Solution;
use derive_more::{Add, Deref, DerefMut, Div, Mul, Sub};
use nom::IResult;
use nom::bytes::complete::tag;
use nom::character::complete::digit1;
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::ops::{Div, Mul};

type Light = usize;

#[derive(Debug, Default, Deref, DerefMut)]
struct Lights(HashSet<Light>);

impl Lights {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(separated_list1(tag(","), digit1), |connections| {
            Self(
                connections
                    .iter()
                    .map(|light: &&str| light.parse().unwrap())
                    .collect(),
            )
        })(input)
    }

    // Note: This won't be accurate until its inside Connections
    fn connection_type(&self) -> ConnectionType {
        match self.len() {
            2 => ConnectionType::Corner,
            3 => ConnectionType::Edge,
            4 => ConnectionType::Inner,
            _ => panic!("Invalid number of connections on light, or improper use of method"),
        }
    }
}

struct PartialConnection(Light, Lights);

impl PartialConnection {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(
            separated_pair(digit1, tag("-"), Lights::parser),
            |(light, lights)| Self(light.parse().unwrap(), lights),
        )(input)
    }
}

#[derive(Debug, Eq, PartialEq)]
#[repr(u8)]
enum ConnectionType {
    Corner = 2,
    Edge = 3,
    Inner = 4,
}

impl ConnectionType {
    fn is_corner(&self) -> bool {
        *self == ConnectionType::Corner
    }

    fn is_edge(&self) -> bool {
        *self == ConnectionType::Edge
    }
}

#[derive(Debug, Default, Deref, DerefMut)]
struct Connections(HashMap<Light, Lights>);

impl Connections {
    fn add_partial(&mut self, partial_connection: PartialConnection) {
        let PartialConnection(light, connections) = partial_connection;

        // Add the connections to the listed light
        let entry = self.entry(light).or_default();
        for light in connections.iter().copied() {
            entry.insert(light);
        }

        // Add each listed light as a connection to each other light
        for connection in connections.iter().copied() {
            self.entry(connection).or_default().insert(light);
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Add, Sub, Mul, Div)]
struct GridPosition(isize, isize);

impl From<(usize, usize)> for GridPosition {
    fn from(value: (usize, usize)) -> Self {
        Self(value.0 as isize, value.1 as isize)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Add, Sub)]
struct GeoPosition(isize, isize);

// impl GeoPosition {
//     fn from_grid(grid: GridPosition, offset: GeoPosition, multiplier: (isize, isize)) -> Self {
//         let temp = GeoPosition(grid.0, grid.1);
//         (temp * GeoPosition(multiplier.0, multiplier.1)) + offset
//     }
// }

impl Mul for GeoPosition {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0, self.1 * rhs.1)
    }
}

impl Div for GeoPosition {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0, self.1 / rhs.1)
    }
}

impl Mul<GridPosition> for GeoPosition {
    type Output = Self;

    fn mul(self, rhs: GridPosition) -> Self::Output {
        Self(self.0 * rhs.0, self.1 * rhs.1)
    }
}

impl Div<GridPosition> for GeoPosition {
    type Output = Self;

    fn div(self, rhs: GridPosition) -> Self::Output {
        Self(self.0 / rhs.0, self.1 / rhs.1)
    }
}

impl fmt::Display for GeoPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(Debug, Copy, Clone)]
struct KnownPosition {
    light: Light,
    pos: GeoPosition,
}

impl KnownPosition {
    fn new(light: Light, pos: GeoPosition) -> KnownPosition {
        KnownPosition { light, pos }
    }
}

#[derive(Debug, Default, Deref, DerefMut, PartialEq)]
struct Grid(Vec<Vec<Light>>);

impl Grid {
    fn from_connections(mut connections: Connections) -> Self {
        // We need to start by finding a corner
        let corner = connections
            .iter()
            .find_map(|(light, connections)| {
                connections.connection_type().is_corner().then_some(*light)
            })
            .expect("No corners found");

        // We are told that the grid is square so🤞🏻
        let size = connections.len().isqrt();
        let mut first_row = Vec::with_capacity(size);

        first_row.push(corner);
        connections.remove(&corner);

        // Now we need to find the rest of the row, we'll start with any 3x connection that includes
        // the corner, then repeat that process.
        let mut last_light = corner;
        while let Some(next_light) = connections.iter().find_map(|(light, connections)| {
            if connections.contains(&last_light) && connections.connection_type().is_edge() {
                Some(*light)
            } else {
                None
            }
        }) {
            first_row.push(next_light);
            connections.remove(&next_light);
            last_light = next_light;
        }

        // Finally we'll get the corner to end out the row
        let next_light = connections
            .iter()
            .find_map(|(light, connections)| {
                if connections.contains(&last_light) && connections.connection_type().is_corner() {
                    Some(*light)
                } else {
                    None
                }
            })
            .unwrap();
        first_row.push(next_light);
        connections.remove(&next_light);

        // We can now find each of the next rows. Each light in the next row will be the only
        // remaining connection for the row above it, so this gets easier
        let mut rows = Vec::with_capacity(size);
        rows.push(first_row);

        for row_i in 1..size {
            let mut row = Vec::with_capacity(size);
            for light_above in rows[row_i - 1].iter() {
                let next_light = connections
                    .iter()
                    .find_map(|(light, connections)| {
                        if connections.contains(light_above) {
                            Some(*light)
                        } else {
                            None
                        }
                    })
                    .unwrap();

                row.push(next_light);
                connections.remove(&next_light);
            }
            rows.push(row);
        }

        Self(rows)
    }

    fn centre_light(&self) -> Light {
        let midpoint = self.len() / 2;
        self[midpoint][midpoint]
    }

    fn find_light(&self, light: Light) -> GridPosition {
        let size = self.len();
        for row_i in 0..size {
            for column_i in 0..size {
                if self[row_i][column_i] == light {
                    return (row_i, column_i).into();
                }
            }
        }
        panic!("Light {light} not found");
    }

    fn rotate_90(&mut self) {
        let size = self.len();
        let mut rows = vec![vec![0; size]; size];

        for row_i in 0..size {
            for column_i in 0..size {
                rows[row_i][column_i] = self[column_i][size - row_i - 1]
            }
        }

        self.0 = rows;
    }

    fn flip(&mut self) {
        self.reverse();
    }

    fn zero_offset(&self, known_1: KnownPosition, known_2: KnownPosition) -> GeoPosition {
        // We know the multiplier for each point, and the offset in grid terms so it should be
        // something like actual pos - grid * multiplier
        let multiplier = self.vector_multiplier(known_1, known_2);
        let grid_1 = self.find_light(known_1.light);
        known_1.pos - (multiplier * grid_1)
    }

    fn vector_multiplier(&self, known_1: KnownPosition, known_2: KnownPosition) -> GeoPosition {
        let grid_1 = self.find_light(known_1.light);
        let grid_2 = self.find_light(known_2.light);
        let grid_between = grid_1 - grid_2;
        let vector_between = known_1.pos - known_2.pos;
        vector_between / grid_between
    }

    fn vector_of(
        &self,
        light: Light,
        known_1: KnownPosition,
        known_2: KnownPosition,
    ) -> GeoPosition {
        let grid_pos = self.find_light(light);
        self.vector_multiplier(known_1, known_2) * grid_pos + self.zero_offset(known_1, known_2)
    }

    // So the exact positions of points 1 and 2 will give us a vector we can multiply all lights by
    fn is_orientated(
        &self,
        known_1: KnownPosition,
        known_2: KnownPosition,
        known_3: KnownPosition,
    ) -> bool {
        // 1 == (47, 30)
        // 2 == (29, 59)
        // 3 == (56, 35)

        // The grid does not need to start at 0,0 and that lights are not "1" apart
        // ----------------->
        // |
        // |
        // |   o...........
        // |   .........2..
        // |   .1..........
        // |   ............
        // |   ...3........

        self.vector_of(known_1.light, known_1, known_2) == known_1.pos
            && self.vector_of(known_2.light, known_1, known_2) == known_2.pos
            && self.vector_of(known_3.light, known_1, known_2) == known_3.pos
    }

    fn orientate(
        &mut self,
        known_1: KnownPosition,
        known_2: KnownPosition,
        known_3: KnownPosition,
    ) {
        let test_orientated = |grid: &Grid| grid.is_orientated(known_1, known_2, known_3);

        if test_orientated(self) {
            return;
        }

        // Rotate 3 times to find correct orientation
        for _ in 0..3 {
            self.rotate_90();
            if test_orientated(self) {
                return;
            }
        }

        // Flip and try again
        self.flip();

        if test_orientated(self) {
            return;
        }

        for _ in 0..3 {
            self.rotate_90();
            if test_orientated(self) {
                return;
            }
        }

        panic!("Could not orientate grid")
    }
}

pub struct AdventPuzzle;

impl AdventPuzzle {
    fn input_to_grid(input: &str) -> Grid {
        let connections = input
            .lines()
            .map(PartialConnection::parser)
            .map(IResult::unwrap)
            .map(|(_remainder, partial)| partial)
            .fold(Connections::default(), |mut connections, partial| {
                connections.add_partial(partial);
                connections
            });
        Grid::from_connections(connections)
    }
}

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let grid = Self::input_to_grid(input);
        grid.centre_light().to_string()
    }

    fn part2(input: &str) -> String {
        let known_1 = KnownPosition::new(1, GeoPosition(47, 30));
        let known_2 = KnownPosition::new(2, GeoPosition(29, 59));
        let known_3 = KnownPosition::new(3, GeoPosition(56, 35));

        let mut grid = Self::input_to_grid(input);
        grid.orientate(known_1, known_2, known_3);
        grid.vector_of(2026, known_1, known_2).to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_rotate_90() {
        // 1 2
        // 3 4
        let mut grid = Grid(vec![vec![1, 2], vec![3, 4]]);

        // 2 4
        // 1 3
        grid.rotate_90();
        assert_eq!(grid, Grid(vec![vec![2, 4], vec![1, 3]]));
    }

    #[test]
    fn test_flip() {
        // 1 2
        // 3 4
        let mut grid = Grid(vec![vec![1, 2], vec![3, 4]]);

        // 3 4
        // 1 2
        grid.flip();
        assert_eq!(grid, Grid(vec![vec![3, 4], vec![1, 2]]));
    }

    #[test]
    fn test_part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(AdventPuzzle::part1(input), "6");
    }

    #[test]
    fn test_part2() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        // Can't actually test part 2, but we can test the components
        let mut grid = AdventPuzzle::input_to_grid(input);
        let known_1 = KnownPosition::new(1, GeoPosition(11, 20));
        let known_2 = KnownPosition::new(2, GeoPosition(10, 22));
        let known_3 = KnownPosition::new(3, GeoPosition(12, 20));
        grid.orientate(known_1, known_2, known_3);
        assert_eq!(grid.vector_of(7, known_1, known_2).to_string(), "12,22");
    }
}
