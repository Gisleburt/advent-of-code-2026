use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::newline;
use nom::combinator::map;
use nom::multi::{many1, separated_list1};
use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum CardinalDirection {
    Up,
    Down,
    Right,
    Left,
}

#[derive(Debug, Clone, Deref, DerefMut)]
struct CardinalDirections(HashSet<CardinalDirection>);

impl Default for CardinalDirections {
    fn default() -> Self {
        Self(HashSet::with_capacity(4))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Pos {
    row: usize,
    col: usize,
}

impl Pos {
    fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    fn try_new(row: Option<usize>, col: Option<usize>) -> Option<Self> {
        if let Some(row) = row
            && let Some(col) = col
        {
            Some(Pos { row, col })
        } else {
            None
        }
    }

    fn position_factor(&self) -> usize {
        1 + self.row + (1000 * self.col)
    }
}

trait HasConnection {
    fn connection_up(&self) -> EdgeConnection;
    fn connection_down(&self) -> EdgeConnection;
    fn connection_right(&self) -> EdgeConnection;
    fn connection_left(&self) -> EdgeConnection;
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
enum Trace {
    Obstruction = b'#',
    Damaged = b'.',
    UpDown = b'|',
    RightLeft = b'-',
    DownRight = b'F',
    DownLeft = b'7',
    UpRight = b'L',
    UpLeft = b'J',
}

impl Trace {
    fn base_print_time(&self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Damaged => 0,
            Trace::UpDown => 2,
            Trace::RightLeft => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
        }
    }

    fn parser(input: &str) -> IResult<&str, Self> {
        alt((
            map(tag("."), |_| Trace::Damaged), // cheating ever so slightly as we know this will be most common
            map(tag("#"), |_| Trace::Obstruction),
            map(tag("|"), |_| Trace::UpDown),
            map(tag("-"), |_| Trace::RightLeft),
            map(tag("F"), |_| Trace::DownRight),
            map(tag("7"), |_| Trace::DownLeft),
            map(tag("L"), |_| Trace::UpRight),
            map(tag("J"), |_| Trace::UpLeft),
        ))(input)
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Trace::Obstruction => write!(f, "#"),
            Trace::Damaged => write!(f, "."),
            Trace::UpDown => write!(f, "|"),
            Trace::RightLeft => write!(f, "-"),
            Trace::DownRight => write!(f, "F"),
            Trace::DownLeft => write!(f, "7"),
            Trace::UpRight => write!(f, "L"),
            Trace::UpLeft => write!(f, "J"),
        }
    }
}

impl HasConnection for Trace {
    fn connection_up(&self) -> EdgeConnection {
        match self {
            Trace::Obstruction => EdgeConnection::disconnected(),
            Trace::Damaged => EdgeConnection::unknown(),
            Trace::UpDown => EdgeConnection::connected(),
            Trace::RightLeft => EdgeConnection::disconnected(),
            Trace::DownRight => EdgeConnection::disconnected(),
            Trace::DownLeft => EdgeConnection::disconnected(),
            Trace::UpRight => EdgeConnection::connected(),
            Trace::UpLeft => EdgeConnection::connected(),
        }
    }

    fn connection_down(&self) -> EdgeConnection {
        match self {
            Trace::Obstruction => EdgeConnection::disconnected(),
            Trace::Damaged => EdgeConnection::unknown(),
            Trace::UpDown => EdgeConnection::connected(),
            Trace::RightLeft => EdgeConnection::disconnected(),
            Trace::DownRight => EdgeConnection::connected(),
            Trace::DownLeft => EdgeConnection::connected(),
            Trace::UpRight => EdgeConnection::disconnected(),
            Trace::UpLeft => EdgeConnection::disconnected(),
        }
    }

    fn connection_right(&self) -> EdgeConnection {
        match self {
            Trace::Obstruction => EdgeConnection::disconnected(),
            Trace::Damaged => EdgeConnection::unknown(),
            Trace::UpDown => EdgeConnection::disconnected(),
            Trace::RightLeft => EdgeConnection::connected(),
            Trace::DownRight => EdgeConnection::connected(),
            Trace::DownLeft => EdgeConnection::disconnected(),
            Trace::UpRight => EdgeConnection::connected(),
            Trace::UpLeft => EdgeConnection::disconnected(),
        }
    }

    fn connection_left(&self) -> EdgeConnection {
        match self {
            Trace::Obstruction => EdgeConnection::disconnected(),
            Trace::Damaged => EdgeConnection::unknown(),
            Trace::UpDown => EdgeConnection::disconnected(),
            Trace::RightLeft => EdgeConnection::connected(),
            Trace::DownRight => EdgeConnection::disconnected(),
            Trace::DownLeft => EdgeConnection::connected(),
            Trace::UpRight => EdgeConnection::disconnected(),
            Trace::UpLeft => EdgeConnection::connected(),
        }
    }
}

/// This implementation is useful to do straight off the back of pulling something from the grid
/// without checking if it exists (good for edges)
impl HasConnection for Option<Trace> {
    fn connection_up(&self) -> EdgeConnection {
        self.map(|trace| trace.connection_up())
            .unwrap_or(EdgeConnection::disconnected())
    }

    fn connection_down(&self) -> EdgeConnection {
        self.map(|trace| trace.connection_down())
            .unwrap_or(EdgeConnection::disconnected())
    }

    fn connection_right(&self) -> EdgeConnection {
        self.map(|trace| trace.connection_right())
            .unwrap_or(EdgeConnection::disconnected())
    }

    fn connection_left(&self) -> EdgeConnection {
        self.map(|trace| trace.connection_left())
            .unwrap_or(EdgeConnection::disconnected())
    }
}

/// Tells us if an edge can have a connection. If the answer is unknown:
/// - If there is definitely a connection its `Some(true)`
/// - If there is definitely _isn't_ a connection its `Some(false)`
/// - If there _could_ be a connection, but we don't know for sure, it's `None`
#[derive(Debug, Copy, Clone, PartialEq, Deref, Default)]
struct EdgeConnection(Option<bool>);

impl EdgeConnection {
    fn connected() -> Self {
        Self(Some(true))
    }
    fn disconnected() -> Self {
        Self(Some(false))
    }
    fn unknown() -> Self {
        Self(None)
    }

    /// Merge two edges to test for a connection.
    ///
    /// This will error if one connection is known true, and the other is known false.
    fn merge(self, other: EdgeConnection) -> Result<EdgeConnection, ()> {
        if self.is_some() && other.is_some() && self != other {
            Err(())
        } else {
            Ok(Self(self.or(other.0)))
        }
    }

    fn is_known_connected(&self) -> bool {
        self.0 == Some(true)
    }

    fn is_known_unconnected(&self) -> bool {
        self.0 == Some(false)
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq)]
struct EdgeTest {
    up: EdgeConnection,
    down: EdgeConnection,
    left: EdgeConnection,
    right: EdgeConnection,
}

impl EdgeTest {
    fn known_connections(&self) -> CardinalDirections {
        let mut directions = CardinalDirections::default();

        self.up
            .is_known_connected()
            .then(|| directions.insert(CardinalDirection::Up));
        self.down
            .is_known_connected()
            .then(|| directions.insert(CardinalDirection::Down));
        self.right
            .is_known_connected()
            .then(|| directions.insert(CardinalDirection::Right));
        self.left
            .is_known_connected()
            .then(|| directions.insert(CardinalDirection::Left));

        directions
    }

    /// This function assumes a valid grid. It will not check for invalid connections
    fn collapse(self) -> Option<Trace> {
        match (self.up.0, self.down.0, self.right.0, self.left.0) {
            // UpDown
            (Some(true), Some(true), _, _) => Some(Trace::UpDown),
            (_, _, Some(false), Some(false)) => Some(Trace::UpDown),
            // RightLeft
            (_, _, Some(true), Some(true)) => Some(Trace::RightLeft),
            (Some(false), Some(false), _, _) => Some(Trace::RightLeft),
            // DownRight
            (_, Some(true), Some(true), _) => Some(Trace::DownRight),
            (Some(false), _, _, Some(false)) => Some(Trace::DownRight),
            // DownLeft
            (_, Some(true), _, Some(true)) => Some(Trace::DownLeft),
            (Some(false), _, Some(false), _) => Some(Trace::DownLeft),
            // UpRight
            (Some(true), _, Some(true), _) => Some(Trace::UpRight),
            (_, Some(false), _, Some(false)) => Some(Trace::UpRight),
            // UpLeft
            (Some(true), _, _, Some(true)) => Some(Trace::UpLeft),
            (_, Some(false), Some(false), _) => Some(Trace::UpLeft),
            // Not enough data to collapse
            _ => None,
        }
    }
}

#[derive(Debug, Deref, DerefMut, PartialEq)]
struct Grid(Vec<Vec<Trace>>);

impl Grid {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(separated_list1(newline, many1(Trace::parser)), Grid)(input)
    }

    fn simple_collapse_once(&mut self) -> bool {
        let Pos {
            row: rows,
            col: cols,
        } = self.size();

        let mut did_collapse = false;

        for row in 0..rows {
            for col in 0..cols {
                let candidate = self[row][col];
                // Skip anything we already know
                if candidate != Trace::Damaged {
                    continue;
                }

                let test = EdgeTest {
                    up: self
                        .try_get(row.checked_sub(1), Some(col))
                        .connection_down(),
                    down: self.try_get(row.checked_add(1), Some(col)).connection_up(),
                    right: self
                        .try_get(Some(row), col.checked_add(1))
                        .connection_left(),
                    left: self
                        .try_get(Some(row), col.checked_sub(1))
                        .connection_right(),
                };

                if let Some(trace) = test.collapse() {
                    self[row][col] = trace;
                    did_collapse = true;
                }
            }
        }
        did_collapse
    }

    fn try_get(&self, row: Option<usize>, col: Option<usize>) -> Option<Trace> {
        if let Some(row) = row
            && let Some(col) = col
        {
            self.get(row).and_then(|row| row.get(col)).copied()
        } else {
            None
        }
    }

    fn size(&self) -> Pos {
        Pos {
            row: self.len(),
            col: self.get(0).map(|v| v.len()).unwrap_or_default(),
        }
    }

    fn cost(&self) -> usize {
        let Pos {
            row: rows,
            col: cols,
        } = self.size();

        let mut total = 0;

        for row in 0..rows {
            for col in 0..cols {
                let pos = Pos { row, col };
                total += self[row][col].base_print_time() * pos.position_factor();
            }
        }

        total
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.iter() {
            for col in row.iter() {
                write!(f, "{col}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let mut grid = Grid::parser(input).unwrap().1;
        while grid.simple_collapse_once() {}
        print!("{grid}");
        grid.cost().to_string()
    }

    fn part2(_input: &str) -> String {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_edge_connection_merge() {
        let connected = EdgeConnection::connected();
        let disconnected = EdgeConnection::disconnected();
        let unknown = EdgeConnection::unknown();

        // No known
        assert_eq!(unknown.merge(unknown), Ok(unknown));

        // One side known
        assert_eq!(connected.merge(unknown), Ok(connected));
        assert_eq!(disconnected.merge(unknown), Ok(disconnected));

        // Both sides known
        assert_eq!(connected.merge(connected), Ok(connected));
        assert_eq!(disconnected.merge(disconnected), Ok(disconnected));
        assert_eq!(connected.merge(disconnected), Err(()));
    }

    #[test]
    fn test_position_factor() {
        assert_eq!(1, Pos::new(0, 0).position_factor());
        assert_eq!(2026, Pos::new(26 - 1, 3 - 1).position_factor());
    }

    #[test]
    fn test_grid_parser() {
        let input = "F-7
|#|
L-J";
        let grid = Grid::parser(input).unwrap().1;

        let expected = Grid(vec![
            vec![Trace::DownRight, Trace::RightLeft, Trace::DownLeft],
            vec![Trace::UpDown, Trace::Obstruction, Trace::UpDown],
            vec![Trace::UpRight, Trace::RightLeft, Trace::UpLeft],
        ]);
        assert_eq!(grid, expected);
    }

    #[test]
    fn test_grid_cost() {
        let input = "F-7
|#|
L-J";
        let grid = Grid::parser(input).unwrap().1;

        assert_eq!(grid.cost(), 50104);
    }

    #[test]
    fn test_grid_simple_collapse_once() {
        let expected = Grid(vec![
            vec![Trace::DownRight, Trace::RightLeft, Trace::DownLeft],
            vec![Trace::UpDown, Trace::Obstruction, Trace::UpDown],
            vec![Trace::UpRight, Trace::RightLeft, Trace::UpLeft],
        ]);

        let input = ".-.
|#|
.-.";
        let mut grid = Grid::parser(input).unwrap().1;
        while grid.simple_collapse_once() {}

        let input = "F.7
.#.
L.J";
        let mut grid = Grid::parser(input).unwrap().1;
        while grid.simple_collapse_once() {}

        assert_eq!(grid, expected);
    }

    #[test]
    fn test_part1() {
        // Tiny example
        let input = "F-7
|#|
L-J";
        assert_eq!(AdventPuzzle::part1(input), "50104");

        // Proper example
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(AdventPuzzle::part1(input), "1853455");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
