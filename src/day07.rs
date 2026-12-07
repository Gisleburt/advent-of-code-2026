use crate::solution::Solution;
use derive_more::{Add, Deref, From, Sub};
use nom::AsChar;
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::{tag, take_while};
use nom::character::complete::{i64, newline};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::{separated_pair, tuple};

#[derive(Debug, Deref, PartialEq, Clone, From)]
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

#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    Exact {
        subject: Node,
        pos: Vector,
    },
    Relative {
        subject: Node,
        from: Node,
        diff: Vector,
    },
    Between {
        subject: Node,
        a: Node,
        b: Node,
    },
}

impl Instruction {
    fn exact_parser(input: &str) -> IResult<&str, Instruction> {
        // X is at 123,456
        map(
            separated_pair(Node::parser, tag(" is at "), Vector::parser),
            |(subject, pos): (Node, Vector)| Instruction::Exact { subject, pos },
        )(input)
    }

    fn relative_parser(input: &str) -> IResult<&str, Instruction> {
        // Y is -2,+8 from X
        map(
            tuple((
                Node::parser,
                tag(" is "),
                Vector::parser,
                tag(" from "),
                Node::parser,
            )),
            |parsed| Instruction::Relative {
                subject: parsed.0,
                diff: parsed.2,
                from: parsed.4,
            },
        )(input)
    }

    fn between_parser(input: &str) -> IResult<&str, Instruction> {
        // Z is between X and Y
        map(
            tuple((
                Node::parser,
                tag(" is between "),
                Node::parser,
                tag(" and "),
                Node::parser,
            )),
            |parsed| Instruction::Between {
                subject: parsed.0,
                a: parsed.2,
                b: parsed.4,
            },
        )(input)
    }

    fn parser(input: &str) -> IResult<&str, Instruction> {
        alt((
            Self::exact_parser,
            Self::relative_parser,
            Self::between_parser,
        ))(input)
    }

    fn parse_many(input: &str) -> IResult<&str, Vec<Instruction>> {
        separated_list1(newline, Self::parser)(input)
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(_input: &str) -> String {
        todo!()
    }

    fn part2(_input: &str) -> String {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_instruction_parser() {
        let input = "X is at 123,456";
        let instruction = Instruction::parser(input).unwrap().1;
        let expected_exact = Instruction::Exact {
            subject: Node("X".to_string()),
            pos: Vector { x: 123, y: 456 },
        };
        assert_eq!(instruction, expected_exact);

        let input = "Y is -2,+8 from X";
        let instruction = Instruction::parser(input).unwrap().1;
        let expected_relative = Instruction::Relative {
            subject: Node("Y".to_string()),
            from: Node("X".to_string()),
            diff: Vector { x: -2, y: 8 },
        };
        assert_eq!(instruction, expected_relative);

        let input = "Z is between X and Y";
        let instruction = Instruction::parser(input).unwrap().1;
        let expected_between = Instruction::Between {
            subject: Node("Z".to_string()),
            a: Node("X".to_string()),
            b: Node("Y".to_string()),
        };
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

    #[ignore]
    #[test]
    fn test_part1() {
        let input = "";
        assert_eq!(AdventPuzzle::part1(input), "");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
