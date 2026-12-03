use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
enum Waypoint {
    Orange = 0,
    Yellow = 1,
    Green = 2,
    Blue = 3,
    Violet = 4,
    Red = 5,
}

#[derive(Debug, Error)]
enum WaypointParseError {
    #[error("'{0}' is not a Waypoint")]
    NotAWayPoint(char),
    #[error("No data found")]
    NoData,
}

impl TryFrom<char> for Waypoint {
    type Error = WaypointParseError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(WaypointParseError::NotAWayPoint(value)),
        }
    }
}

impl Waypoint {
    fn distance_to(self, next: Waypoint) -> usize {
        if self == next {
            6
        } else {
            (6 + next as usize - self as usize) % 6
        }
    }
}

#[derive(Deref, DerefMut)]
struct Waypoints(Vec<Waypoint>);

impl FromStr for Waypoints {
    type Err = WaypointParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .lines()
            .next()
            .ok_or(WaypointParseError::NoData)?
            .chars()
            .map(Waypoint::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Waypoints(inner))
    }
}

pub struct AdventPuzzle;

impl AdventPuzzle {
    fn distance_travelled(waypoints: &Waypoints) -> usize {
        let (_last_waypoint, distance) = waypoints
            .iter()
            .fold((Waypoint::Red, 0), |(current, distance), &next| {
                (next, distance + current.distance_to(next))
            });
        distance
    }
}

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let waypoints = Waypoints::from_str(input).unwrap();

        Self::distance_travelled(&waypoints).to_string()
    }

    fn part2(input: &str) -> String {
        let mut waypoints = Waypoints::from_str(input).unwrap();
        waypoints.sort_by(|a, b| b.cmp(a));

        Self::distance_travelled(&waypoints).to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(Waypoint::Red.distance_to(Waypoint::Yellow), 2);
        assert_eq!(Waypoint::Orange.distance_to(Waypoint::Red), 5);
        assert_eq!(Waypoint::Violet.distance_to(Waypoint::Blue), 5);
    }

    #[test]
    fn test_part1() {
        let input = "obbvb";
        assert_eq!(AdventPuzzle::part1(input), "16");

        let input = "roygbv";
        assert_eq!(AdventPuzzle::part1(input), "11");

        let input = "vbgyor";
        assert_eq!(AdventPuzzle::part1(input), "30");

        let input = "vvvvvv";
        assert_eq!(AdventPuzzle::part1(input), "35");
    }

    #[test]
    fn test_part2() {
        let input = "vrvbvg";
        assert_eq!(AdventPuzzle::part2(input), "33");

        let input = "groovyyoyo";
        assert_eq!(AdventPuzzle::part2(input), "55");

        let input = "roygbvroygbvroygbv";
        assert_eq!(AdventPuzzle::part2(input), "103");
    }
}
