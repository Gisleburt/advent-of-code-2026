use crate::solution::Solution;
use std::ops::Deref;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Copy, Clone, PartialEq)]
#[repr(usize)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

#[derive(Debug, Error)]
enum WaypointParseError {
    #[error("'{0}' is not a Waypoint")]
    NotAWayPoint(char),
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

struct Waypoints(Vec<Waypoint>);

impl Deref for Waypoints {
    type Target = Vec<Waypoint>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromStr for Waypoints {
    type Err = WaypointParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .chars()
            .map(Waypoint::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Waypoints(inner))
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let mut total = 0;

        let waypoints = Waypoints::from_str(input.lines().next().unwrap()).unwrap();
        let mut waypoint_iter = waypoints.iter();
        let mut current = Waypoint::Red;

        while let Some(&next) = waypoint_iter.next() {
            let step = current.distance_to(next);
            total += step;
            current = next;
        }

        total.to_string()
    }

    fn part2(_input: &str) -> String {
        todo!()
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

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
