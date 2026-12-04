use crate::day03::FeatureError::NotAFeature;
use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use std::ops::Add;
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

struct Square;

#[derive(Copy, Clone, PartialEq, Debug)]
struct Vector {
    x: isize,
    y: isize,
}

impl Vector {
    fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    /// We're going to make vectors go right and down (both positive)
    /// --- x
    /// | \
    /// y
    /// Then we need to find the vector that's the same length but rotated clockwise 90 degrees
    /// --- x
    /// | /
    /// y
    /// Let's say we start with 3, 1, then when we rotate it, it'll be -1, 3
    fn rotate_90(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    fn as_usize_tuple(self) -> (usize, usize) {
        (self.x as usize, self.y as usize)
    }
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.x,
        }
    }
}

#[derive(Deref, DerefMut)]
struct Grid(Vec<Vec<Feature>>);

impl Grid {
    fn width(&self) -> usize {
        self.0.len()
    }

    fn height(&self) -> usize {
        self.len()
    }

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
                    Some(Square)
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

    fn get_diamonds_at(&self, row: usize, col: usize) -> Vec<Square> {
        // Skip squares if there's no tree there
        if self.feature_at(row, col) != Some(Feature::Tree) {
            return Vec::with_capacity(0);
        }

        let next_row = row + 1;
        let next_col = col + 1;

        // We need to find every tree in the quadrant down and right from the current tree
        let height = self.height() - next_row;
        let width = self.width() - next_col;
        let mut trees = Vec::with_capacity(width * height);

        for r in next_row..self.height() {
            for c in next_col..self.width() {
                if self.is_tree_at(r, c) {
                    trees.push(Vector::new(r as isize, c as isize));
                }
            }
        }

        let current_tree = Vector::new(row as isize, col as isize);

        trees
            .iter()
            .filter_map(|&v| {
                // We know the current position and current position + v are trees, so we only need to
                // see what happens when we add the rotated v to each
                let rotated = v.rotate_90();
                let maybe_tree_1 = (current_tree + rotated).as_usize_tuple();
                let maybe_tree_2 = (current_tree + v + rotated).as_usize_tuple();
                if self.is_tree_at(maybe_tree_1.0, maybe_tree_1.1)
                    && self.is_tree_at(maybe_tree_2.0, maybe_tree_2.1)
                {
                    Some(Square)
                } else {
                    None
                }
            })
            .collect()
    }

    fn get_diamonds(&self) -> Vec<Square> {
        let mut squares = Vec::new();

        // Loop through every row
        self.iter().enumerate().for_each(|(r, row)| {
            // Loop through every column
            row.iter()
                .enumerate()
                .for_each(|(c, _col)| squares.append(&mut self.get_diamonds_at(r, c)));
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

    fn part2(input: &str) -> String {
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
        let total_squares = grid.get_squares().len() + grid.get_diamonds().len();
        total_squares.to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_vector_rotate_90() {
        let v = Vector::new(3, 1);
        let rotated = v.rotate_90();
        assert_eq!(rotated, Vector::new(-1, 3));
        let rotated = rotated.rotate_90();
        assert_eq!(rotated, Vector::new(-3, -1));
        let rotated = rotated.rotate_90();
        assert_eq!(rotated, Vector::new(1, -3));
        let rotated = rotated.rotate_90();
        assert_eq!(rotated, Vector::new(3, 1));
    }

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
        // 1
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(AdventPuzzle::part2(input), "1");

        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!(AdventPuzzle::part2(input), "1");

        let input = "..#..
.....
#...#
.....
..#..";
        assert_eq!(AdventPuzzle::part2(input), "1");

        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(AdventPuzzle::part2(input), "1");

        // 6

        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(AdventPuzzle::part2(input), "6");

        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(AdventPuzzle::part2(input), "6");

        // 5

        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(AdventPuzzle::part2(input), "5");

        // 196

        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(AdventPuzzle::part2(input), "5");
    }
}
