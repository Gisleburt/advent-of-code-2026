use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Error)]
enum InstructionParsingError {
    #[error("Unknown Instruction {0}")]
    UnknownInstruction(char),
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Instruction {
    fn next(self) -> Self {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }
}

impl TryFrom<char> for Instruction {
    type Error = InstructionParsingError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            c => Err(InstructionParsingError::UnknownInstruction(c)),
        }
    }
}

#[derive(Debug, Deref, DerefMut, Clone)]
struct Code(Vec<Instruction>);

impl Code {
    fn next(&mut self) {
        for i in 0..self.len() {
            self[i] = self[i].next();
            if self[i] != Instruction::Red {
                return;
            }
        }
        self.push(Instruction::Red);
    }
}

impl FromStr for Code {
    type Err = InstructionParsingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions: Result<Vec<_>, _> = s.chars().map(Instruction::try_from).collect();
        Ok(Self(instructions?))
    }
}

#[derive(Debug, Deref, DerefMut, Clone)]
struct DamagedCode(Vec<Option<Instruction>>);

impl FromStr for DamagedCode {
    type Err = InstructionParsingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions: Result<Vec<_>, _> = s
            .chars()
            .map(|c| match c {
                '?' => Ok(None),
                _ => Ok(Some(Instruction::try_from(c)?)),
            })
            .collect();
        Ok(Self(instructions?))
    }
}

impl DamagedCode {
    fn can_be_fixed_with(&self, code: &Code) -> bool {
        self.iter()
            .zip(code.iter().cycle())
            .all(|(&left, &right)| left.is_none() || left == Some(right))
    }

    fn fewest_repeats(&self) -> usize {
        let mut code = Code(Vec::with_capacity(self.len()));

        loop {
            code.next();
            if self.can_be_fixed_with(&code) {
                return code.len();
            }
        }
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        input
            .lines()
            .map(DamagedCode::from_str)
            .map(Result::unwrap)
            .map(|damaged_code| damaged_code.fewest_repeats())
            .sum::<usize>()
            .to_string()
    }

    fn part2(input: &str) -> String {
        let input: String = input.lines().collect();
        Self::part1(&input)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_can_be_fixed_with() {
        let damaged = DamagedCode::from_str("o??v???y").unwrap();
        let code = Code::from_str("ovyvo").unwrap();
        assert!(damaged.can_be_fixed_with(&code));

        let damaged = DamagedCode::from_str("??bg?v??").unwrap();
        let code = Code::from_str("bvbg").unwrap();
        assert!(damaged.can_be_fixed_with(&code));

        let damaged = DamagedCode::from_str("??b?????").unwrap();
        let code = Code::from_str("b").unwrap();
        assert!(damaged.can_be_fixed_with(&code));

        let damaged = DamagedCode::from_str("???").unwrap();
        let code = Code::from_str("r").unwrap();
        assert!(damaged.can_be_fixed_with(&code));
    }

    #[test]
    fn test_fewest_repeats() {
        let damaged = DamagedCode::from_str("o??v???y").unwrap();
        assert_eq!(damaged.fewest_repeats(), 5);

        let damaged = DamagedCode::from_str("??bg?v??").unwrap();
        assert_eq!(damaged.fewest_repeats(), 4);

        let damaged = DamagedCode::from_str("??b?????").unwrap();
        assert_eq!(damaged.fewest_repeats(), 1);

        let damaged = DamagedCode::from_str("???").unwrap();
        assert_eq!(damaged.fewest_repeats(), 1);
    }

    #[test]
    fn test_part1() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(AdventPuzzle::part1(input), "16");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(AdventPuzzle::part2(input), "16");
    }
}
