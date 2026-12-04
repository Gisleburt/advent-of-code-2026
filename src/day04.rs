use crate::solution::Solution;
use derive_more::{Deref, DerefMut};
use std::fmt;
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

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Red => write!(f, "Red"),
            Self::Orange => write!(f, "Orange"),
            Self::Yellow => write!(f, "Yellow"),
            Self::Green => write!(f, "Green"),
            Self::Blue => write!(f, "Blue"),
            Self::Violet => write!(f, "Violet"),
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

#[derive(Debug, Error)]
enum DamagedCodeError {
    #[error("Could not apply code, expected '{0}', got '{1}'")]
    CouldNotApply(Instruction, Instruction),
}

#[derive(Debug, Deref, DerefMut, Clone, PartialEq)]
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
    fn blank_with_length(length: usize) -> Self {
        Self(vec![None; length])
    }

    fn can_be_fixed_with(&self, code: &Code) -> bool {
        self.iter()
            .zip(code.iter().cycle())
            .all(|(&left, &right)| left.is_none() || left == Some(right))
    }

    fn fewest_repeats(&self) -> usize {
        let max = self.len();

        for size in 1..max {
            if self.check_possible_size(size) {
                return size;
            }
        }

        // let mut code = Code(Vec::with_capacity(self.len()));
        //
        // loop {
        //     code.next();
        //     if self.can_be_fixed_with(&code) {
        //         return code.len();
        //     }
        // }

        max
    }

    fn apply(&mut self, other: &[Option<Instruction>]) -> Result<(), DamagedCodeError> {
        // We need to check both are the same size
        assert!(
            self.len() >= other.len(),
            "Tester must be longer than thing being tested"
        );

        self.0
            .iter_mut()
            .zip(other.iter().copied())
            .map(|(s, o)| {
                // If they're both set and both in different, there's an error
                if let Some((s, o)) = s.zip(o)
                    && s != o
                {
                    return Err(DamagedCodeError::CouldNotApply(s, o));
                }

                *s = s.or(o);
                Ok(())
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(())
    }

    fn check_possible_size(&self, size: usize) -> bool {
        let mut tester = Self::blank_with_length(size);
        self.0
            .chunks(size)
            .map(|chunk| tester.apply(chunk))
            .all(|r| r.is_ok())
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
    fn test_blank_with_length() {
        let damaged = DamagedCode::blank_with_length(2);
        assert_eq!(&damaged.0, &[None, None]);
    }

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
    fn test_apply() {
        let mut tester = DamagedCode(vec![None, None]);
        let damaged_code = DamagedCode(vec![
            None,
            None,
            Some(Instruction::Red),
            None,
            None,
            Some(Instruction::Green),
        ]);
        tester.apply(&damaged_code.0[0..2]).unwrap();
        assert_eq!(tester, DamagedCode(vec![None, None]));
        tester.apply(&damaged_code.0[2..4]).unwrap();
        assert_eq!(tester, DamagedCode(vec![Some(Instruction::Red), None]));
        tester.apply(&damaged_code.0[4..6]).unwrap();
        assert_eq!(
            tester,
            DamagedCode(vec![Some(Instruction::Red), Some(Instruction::Green)])
        );

        // This should also work if the repeat isn't perfect
        let mut tester = DamagedCode(vec![None, None]);
        let damaged_code =
            DamagedCode(vec![None, Some(Instruction::Green), Some(Instruction::Red)]);
        tester.apply(&damaged_code.0[0..2]).unwrap();
        assert_eq!(tester, DamagedCode(vec![None, Some(Instruction::Green)]));
        tester.apply(&damaged_code.0[2..]).unwrap();
        assert_eq!(
            tester,
            DamagedCode(vec![Some(Instruction::Red), Some(Instruction::Green)])
        );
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
