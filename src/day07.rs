use crate::solution::Solution;
use core::fmt;
use derive_more::{Add, Deref, DerefMut, Display, From, Sub};
use nom::AsChar;
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::{tag, take_while};
use nom::character::complete::{i64, newline};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::{separated_pair, tuple};
use std::collections::HashMap;
use std::ops::{Div, Mul};

#[derive(Debug, Deref, Display, PartialEq, Eq, Clone, Hash, From)]
struct Node(String);

impl Node {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(take_while(AsChar::is_alpha), |c: &str| Node(c.to_string()))(input)
    }
}

#[derive(Debug, PartialEq, Copy, Clone, Add, Sub)]
struct Vector {
    x: i64,
    y: i64,
}

impl Vector {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(separated_pair(i64, tag(","), i64), |(x, y)| Self { x, y })(input)
    }
}

impl Mul<i64> for Vector {
    type Output = Vector;

    fn mul(self, rhs: i64) -> Self::Output {
        Vector {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<i64> for Vector {
    type Output = Vector;

    fn div(self, rhs: i64) -> Self::Output {
        Vector {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl fmt::Display for Vector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Debug, PartialEq, Clone)]
struct ExactInstruction {
    subject: Node,
    pos: Vector,
}

impl ExactInstruction {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(
            separated_pair(Node::parser, tag(" is at "), Vector::parser),
            |(subject, pos): (Node, Vector)| ExactInstruction { subject, pos },
        )(input)
    }
}

#[derive(Debug, PartialEq, Clone)]
struct RelativeInstruction {
    subject: Node,
    from: Node,
    diff: Vector,
}

impl RelativeInstruction {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(
            tuple((
                Node::parser,
                tag(" is "),
                Vector::parser,
                tag(" from "),
                Node::parser,
            )),
            |parsed| RelativeInstruction {
                subject: parsed.0,
                diff: parsed.2,
                from: parsed.4,
            },
        )(input)
    }
}

#[derive(Debug, PartialEq, Clone)]
struct BetweenInstruction {
    subject: Node,
    a: Node,
    b: Node,
}

impl BetweenInstruction {
    fn parser(input: &str) -> IResult<&str, Self> {
        map(
            tuple((
                Node::parser,
                tag(" is between "),
                Node::parser,
                tag(" and "),
                Node::parser,
            )),
            |parsed| BetweenInstruction {
                subject: parsed.0,
                a: parsed.2,
                b: parsed.4,
            },
        )(input)
    }

    fn links_to(&self, other: &BetweenInstruction) -> bool {
        self.a == other.a || self.a == other.b || self.b == other.a || self.b == other.b
    }
}

#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    Exact(ExactInstruction),
    Relative(RelativeInstruction),
    Between(BetweenInstruction),
}

impl Instruction {
    fn parser(input: &str) -> IResult<&str, Instruction> {
        alt((
            map(ExactInstruction::parser, Instruction::Exact),
            map(RelativeInstruction::parser, Instruction::Relative),
            map(BetweenInstruction::parser, Instruction::Between),
        ))(input)
    }

    fn parse_many(input: &str) -> IResult<&str, Vec<Instruction>> {
        separated_list1(newline, Self::parser)(input)
    }

    fn is_exact(&self) -> bool {
        matches!(self, Instruction::Exact { .. })
    }

    fn between(self) -> Option<BetweenInstruction> {
        match self {
            Self::Between(between) => Some(between),
            _ => None,
        }
    }
}

#[derive(Debug, Deref, DerefMut)]
struct Locations(HashMap<Node, Vector>);

impl Locations {
    fn is_insertable(&self, instruction: &Instruction) -> bool {
        match instruction {
            Instruction::Exact(_) => true,
            Instruction::Relative(relative) => {
                self.contains_key(&relative.from) || self.contains_key(&relative.subject)
            }
            Instruction::Between(between) => {
                (self.contains_key(&between.a) && self.contains_key(&between.b))
                    || (self.contains_key(&between.a) && self.contains_key(&between.subject))
                    || (self.contains_key(&between.subject) && self.contains_key(&between.b))
            }
        }
    }

    fn insert_exact(&mut self, exact: ExactInstruction) {
        self.insert(exact.subject, exact.pos);
    }

    /// Panics if `relative.from` or `relative.subject` has not yet been inserted
    fn insert_relative(&mut self, relative: RelativeInstruction) {
        // From is unknown
        if let Some(&from) = self.get(&relative.from) {
            let pos = from + relative.diff;
            self.insert(relative.subject, pos);
            return;
        }

        // Subject is unknown
        if let Some(&subject) = self.get(&relative.subject) {
            let pos = subject - relative.diff;
            self.insert(relative.from, pos);
            return;
        }

        panic!("Either from or subject must be known");
    }

    /// Panics if more than one of `between.subject`, `between.a` or `between.b` is unknown
    fn insert_between(&mut self, between: BetweenInstruction) {
        // If we have `a` and `b`, `subject` is between
        if let Some(&a) = self.get(&between.a)
            && let Some(&b) = self.get(&between.b)
        {
            let pos = ((a - b) / 2) + b;
            self.insert(between.subject, pos);
            return;
        }

        // If we have `subject` and `a`, `b` is same distance again
        if let Some(&subject) = self.get(&between.subject)
            && let Some(&a) = self.get(&between.a)
        {
            let pos = subject - (a - subject);
            self.insert(between.b, pos);
            return;
        }

        // If we have `subject` and `b`, `a` is same distance again
        if let Some(&subject) = self.get(&between.subject)
            && let Some(&b) = self.get(&between.b)
        {
            let pos = subject - (b - subject);
            self.insert(between.a, pos);
            return;
        }

        panic!("Between only works if two nodes are know");
    }

    fn insert_instruction(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::Exact(exact) => self.insert_exact(exact),
            Instruction::Relative(relative) => self.insert_relative(relative),
            Instruction::Between(between) => self.insert_between(between),
        }
    }

    fn from_instructions(mut instructions: Vec<Instruction>) -> Self {
        let mut locations = Self(HashMap::with_capacity(instructions.len()));

        // Get all exact locations and put them straight in
        instructions
            .extract_if(.., |i| i.is_exact())
            .for_each(|instruction| locations.insert_instruction(instruction));

        loop {
            let previous_len = instructions.len();

            // We need to store this temporarily to avoid double borrow of locations
            let ready = instructions
                .extract_if(.., |i| locations.is_insertable(i))
                .collect::<Vec<_>>();
            ready
                .into_iter()
                .for_each(|instruction| locations.insert_instruction(instruction));

            if instructions.len() == previous_len {
                dbg!(instructions.len());
                break;
            }
        }

        // At this point, all the easy stuff is done, so next we need to find sets of "between"s
        // For example if A and D is known, and B is between A and C, and C is between B and D, then
        // B and C are equidistant between A and D.

        let mut betweens = instructions
            .into_iter()
            .filter_map(|i| i.between())
            .collect::<Vec<_>>();

        // First we need to find which Between have either an `.a` or `.b` that is known.
        loop {
            // We'll always assume the worst case for speed over memory efficiency
            let mut chain = Vec::with_capacity(betweens.len());

            // This gets the first between where _one_ of the a's or b's is known
            let Some(first) = betweens
                .extract_if(.., |between| {
                    locations.contains_key(&between.a) || locations.contains_key(&between.b)
                })
                .next()
            else {
                break;
            };

            // I need to rethink this bit
            let mut previous = first.clone();
            chain.push(first);
            while let Some(next) = betweens
                .extract_if(.., |between| {
                    // A bit of a grim way to remove the next item and clone it at the same time
                    if between.links_to(&previous) {
                        previous = between.clone();
                        true
                    } else {
                        false
                    }
                })
                .next()
            {
                chain.push(next)
            }

            // We need to know the total length of the chain, it'll actually be one longer than the
            // number of parts eg, known0 -> ?1 -> ?2 -> ?3 -> known4 // len = 4
            let count = (chain.len() + 1) as i64;

            // We need references to the first and last items (this should work if they're the same
            // node, but they shouldn't be because that will already be picked up elsewhere)
            let first = chain.first().unwrap();
            let last = chain.last().unwrap();

            // Finally lets attempt to grab the two known nodes
            let (_, first_known) = locations
                .iter()
                .find(|(n, _)| &&first.a == n || &&first.b == n)
                .unwrap(); // We know this exists at this point
            let Some((_, last_known)) = locations
                .iter()
                .find(|(n, _)| &&last.a == n || &&last.b == n)
            else {
                // If this chain doesn't have an end, lets try for another chain
                continue;
            };

            // This seems weird but its a free way to clear the borrow on locations
            let first_known = first_known.clone();
            let last_known = last_known.clone();

            let vector = (last_known - first_known) / count;

            // Finally we can place every item in the chain as we can now find their position
            for (i, between) in chain.into_iter().enumerate() {
                locations.insert(between.subject, first_known + (vector * (i as i64)));
            }
        }

        locations
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let instructions = Instruction::parse_many(input).unwrap().1;
        let locations = Locations::from_instructions(instructions);
        locations
            .get(&Node("SHOVEL".to_string()))
            .copied()
            .unwrap()
            .to_string()
    }

    fn part2(input: &str) -> String {
        let instructions = Instruction::parse_many(input).unwrap().1;
        let locations = Locations::from_instructions(instructions);
        locations
            .get(&Node("X".to_string()))
            .copied()
            .unwrap()
            .to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_instruction_parser() {
        let input = "X is at 123,456";
        let instruction = Instruction::parser(input).unwrap().1;
        let expected_exact = Instruction::Exact(ExactInstruction {
            subject: Node("X".to_string()),
            pos: Vector { x: 123, y: 456 },
        });
        assert_eq!(instruction, expected_exact);

        let input = "Y is -2,+8 from X";
        let instruction = Instruction::parser(input).unwrap().1;
        let expected_relative = Instruction::Relative(RelativeInstruction {
            subject: Node("Y".to_string()),
            from: Node("X".to_string()),
            diff: Vector { x: -2, y: 8 },
        });
        assert_eq!(instruction, expected_relative);

        let input = "Z is between X and Y";
        let instruction = Instruction::parser(input).unwrap().1;
        let expected_between = Instruction::Between(BetweenInstruction {
            subject: Node("Z".to_string()),
            a: Node("X".to_string()),
            b: Node("Y".to_string()),
        });
        assert_eq!(instruction, expected_between);

        let input = "X is at 123,456
Y is -2,+8 from X
Z is between X and Y";
        let instructions = Instruction::parse_many(input).unwrap().1;

        assert_eq!(
            instructions,
            vec![expected_exact, expected_relative, expected_between]
        );
    }

    #[test]
    fn test_part1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
        assert_eq!(AdventPuzzle::part1(input), "10185,13797");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        // There is no part 2 example
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
