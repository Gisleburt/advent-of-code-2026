use crate::day03::FeatureError::NotAFeature;
use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use thiserror::Error;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Feature {
    Ground,
    Tree,
}

impl Feature {
    fn is_tree(self) -> bool {
        self == Self::Tree
    }
}

#[derive(Debug, Error)]
enum FeatureError {
    #[error("'{0}' is not a Feature, expected '.' or '#'")]
    NotAFeature(char),
}

impl TryFrom<char> for Feature {
    type Error = FeatureError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            c => Err(NotAFeature(c)),
        }
    }
}

struct Square {
    // row: usize,
    // col: usize,
    // len: usize,
}

#[derive(Deref, DerefMut)]
struct Grid(Vec<Vec<Feature>>);

impl Grid {
    fn feature_at(&self, row: usize, col: usize) -> Option<Feature> {
        self.get(row)?.get(col).copied()
    }

    fn is_tree_at(&self, row: usize, col: usize) -> bool {
        self.feature_at(row, col) == Some(Feature::Tree)
    }

    fn get_squares_at(&self, row: usize, col: usize) -> Vec<Square> {
        // Skip squares if there's no tree there
        if self.feature_at(row, col) != Some(Feature::Tree) {
            return Vec::with_capacity(0);
        }

        // For each additional tree found on the current row, we need to check the same distance
        // down. We can skip over all entries before the position we're checking.
        self[row]
            .iter()
            .enumerate()
            .skip(col + 1)
            .filter_map(|(pos, feature)| feature.is_tree().then_some(pos))
            .filter_map(|tree_col| {
                let len = tree_col - col;
                if self.is_tree_at(row + len, col) && self.is_tree_at(row + len, col + len) {
                    Some(Square { /* row, col, len */ })
                } else {
                    None
                }
            })
            .collect()
    }

    fn get_squares(&self) -> Vec<Square> {
        let mut squares = Vec::new();

        // Loop through every row
        self.iter().enumerate().for_each(|(r, row)| {
            // Loop through every column
            row.iter()
                .enumerate()
                .for_each(|(c, _col)| squares.append(&mut self.get_squares_at(r, c)));
        });

        squares
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let grid = Grid(
            input
                .lines()
                .map(|line| {
                    line.chars()
                        .map(Feature::try_from)
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<_, _>>()
                .unwrap(),
        );
        grid.get_squares().len().to_string()
    }

    fn part2(_input: &str) -> String {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        // 1
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(AdventPuzzle::part1(input), "1");

        let input = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(AdventPuzzle::part1(input), "1");

        let input = ".....
.....
.##..
.##..
.....";
        assert_eq!(AdventPuzzle::part1(input), "1");

        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(AdventPuzzle::part1(input), "1");

        // 2
        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(AdventPuzzle::part1(input), "2");

        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(AdventPuzzle::part1(input), "2");

        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(AdventPuzzle::part1(input), "2");

        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(AdventPuzzle::part1(input), "2");

        // 2
        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(AdventPuzzle::part1(input), "2");

        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(AdventPuzzle::part1(input), "2");

        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(AdventPuzzle::part1(input), "2");

        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(AdventPuzzle::part1(input), "2");

        // 5
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(AdventPuzzle::part1(input), "5");

        // 30
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(AdventPuzzle::part1(input), "30");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
