use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use nom::IResult;
use nom::bytes::complete::tag;
use nom::character::complete::digit1;
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use std::collections::{HashMap, HashSet};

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
    fn is_inner(&self) -> bool {
        *self == ConnectionType::Inner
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

#[derive(Debug, Default, Deref)]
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
            for column_i in 0..size {
                let light_above = rows[row_i - 1][column_i];
                let next_light = connections
                    .iter()
                    .find_map(|(light, connections)| {
                        if connections.contains(&light_above) {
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
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let connections = input
            .lines()
            .map(PartialConnection::parser)
            .map(IResult::unwrap)
            .map(|(_remainder, partial)| partial)
            .fold(Connections::default(), |mut connections, partial| {
                connections.add_partial(partial);
                connections
            });
        let grid = Grid::from_connections(connections);
        grid.centre_light().to_string()
    }

    fn part2(_input: &str) -> String {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[ignore]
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

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
