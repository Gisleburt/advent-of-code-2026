use crate::solution::Solution;
use derive_more::{Deref, DerefMut, Display};
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{digit1, space1};
use nom::combinator::map;
use nom::multi::separated_list0;
use nom::sequence::{delimited, preceded, separated_pair};
use std::collections::HashSet;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn parse_instruction_inner(input: &str) -> IResult<&str, Instruction> {
    alt((
        // [bksp]
        map(tag("bksp"), |_| Instruction::Backspace),
        // [oct]
        map(tag("oct"), |_| Instruction::Octal),
        // [A->B]
        map(
            separated_pair(digit1, tag("->"), digit1),
            |(find, replace): (&str, &str)| {
                Instruction::Replace(find.parse().unwrap(), replace.parse().unwrap())
            },
        ),
        // [/A]
        map(preceded(tag("/"), digit1), |v: &str| {
            Instruction::Divide(v.parse().unwrap())
        }),
        // [*A]
        map(preceded(tag("*"), digit1), |v: &str| {
            Instruction::Multiply(v.parse().unwrap())
        }),
        // [A]
        map(digit1, |v: &str| Instruction::Append(v.parse().unwrap())),
    ))(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    delimited(tag("["), parse_instruction_inner, tag("]"))(input)
}

#[derive(Debug, Deref, DerefMut, Clone, PartialEq, Eq, Hash)]
struct Instructions(Vec<Instruction>);

impl Instructions {
    fn every_combination_of(&self, size: usize) -> Vec<Self> {
        if size == 0 {
            return Vec::with_capacity(0);
        }

        let combinations: HashSet<_> = (0..self.len())
            .flat_map(|i| {
                let instruction = self[i];

                let mut combinations = self.every_combination_of(size - 1);

                combinations.iter_mut().for_each(|instructions| {
                    instructions.push(instruction);
                });
                combinations.push(Instructions(vec![instruction]));

                combinations
            })
            .collect();

        combinations.into_iter().collect()
    }
}

fn parse_instructions(input: &str) -> IResult<&str, Instructions> {
    map(separated_list0(space1, parse_instruction), Instructions)(input)
}

#[derive(Default, Debug, Copy, Clone, Deref, Display, Eq, PartialEq, Hash)]
struct Microwave(usize);

impl Microwave {
    fn from_instruction(instructions: &Instructions) -> Microwave {
        Microwave::default().apply_each(instructions)
    }

    fn apply(self, instruction: Instruction) -> Self {
        let next_microwave = match instruction {
            Instruction::Append(value) => self.append(value),
            Instruction::Multiply(value) => self.multiply(value),
            Instruction::Divide(value) => self.divide(value),
            Instruction::Replace(find, replace) => self.replace(find, replace),
            Instruction::Octal => self.octal(),
            Instruction::Backspace => self.backspace(),
        };
        // Microwaves only display 4 digits
        if next_microwave.to_string().len() <= 4 {
            next_microwave
        } else {
            self
        }
    }
    fn apply_each(self, instructions: &Instructions) -> Self {
        instructions
            .iter()
            .fold(self, |microwave, instruction| microwave.apply(*instruction))
    }

    fn append(self, value: usize) -> Self {
        let value = value.to_string();
        Self(format!("{self}{value}").parse().unwrap())
    }

    fn multiply(self, value: usize) -> Self {
        Self(*self * value)
    }

    fn divide(self, value: usize) -> Self {
        Self(*self / value)
    }

    fn replace(self, find: usize, replace: usize) -> Self {
        let find = find.to_string();
        let replace = replace.to_string();
        Self(self.to_string().replace(&find, &replace).parse().unwrap())
    }

    fn octal(self) -> Self {
        Self(format!("{:o}", *self).parse().unwrap())
    }

    fn backspace(self) -> Self {
        let mut string = self.to_string();
        let _ = string.pop();
        if string.is_empty() {
            Self(0)
        } else {
            Self(string.parse().unwrap())
        }
    }
}

struct MicrowavePredictor {
    found_microwaves: HashSet<Microwave>,
    instructions: Instructions,
}

impl MicrowavePredictor {
    fn with_instructions(instructions: Instructions) -> Self {
        // The most possible microwaves
        let mut found_microwaves = HashSet::with_capacity(9999);
        found_microwaves.insert(Microwave(0));
        Self {
            found_microwaves,
            instructions,
        }
    }

    fn apply_instruction_to_microwave(&mut self, microwave: Microwave, instruction: Instruction) {
        let found_microwave = microwave.apply(instruction);
        if !self.found_microwaves.contains(&found_microwave) {
            self.found_microwaves.insert(found_microwave);
            let copied_instructions = self.instructions.clone();
            copied_instructions.iter().for_each(|&next| {
                self.apply_instruction_to_microwave(found_microwave, next);
            })
        }
    }

    fn find_all_possible_microwaves(&mut self) {
        let copied_instructions = self.instructions.clone();
        copied_instructions.iter().for_each(|&next| {
            self.apply_instruction_to_microwave(Microwave(0), next);
        })
    }

    fn sum_found_microwaves(&self) -> usize {
        self.found_microwaves.iter().map(|m| m.0).sum()
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let instructions = parse_instructions(input).unwrap().1;
        let combinations = instructions.every_combination_of(3);
        let unique_results: HashSet<_> = combinations
            .iter()
            .map(Microwave::from_instruction)
            .map(|m| m.0)
            .collect();
        unique_results.iter().sum::<usize>().to_string()
    }

    fn part2(input: &str) -> String {
        let instructions = parse_instructions(input).unwrap().1;
        let mut predictor = MicrowavePredictor::with_instructions(instructions);
        predictor.find_all_possible_microwaves();
        predictor.sum_found_microwaves().to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn append() {
        let microwave = Microwave::default();
        assert_eq!(*microwave.append(1).append(2).append(3), 123);
    }
    #[test]
    fn multiply() {
        let microwave = Microwave(4);
        assert_eq!(*microwave.multiply(3).multiply(2), 24);
    }
    #[test]
    fn divide() {
        let microwave = Microwave(118);
        assert_eq!(*microwave.divide(7).divide(7), 2);
    }
    #[test]
    fn replace() {
        let microwave = Microwave(101);
        assert_eq!(*microwave.replace(1, 8), 808);

        let microwave = Microwave::default();
        assert_eq!(*microwave.replace(0, 8), 8);
    }
    #[test]
    fn octal() {
        let microwave = Microwave(123);
        assert_eq!(*microwave.octal(), 173);
        assert_eq!(*microwave.octal().octal(), 255);
    }
    #[test]
    fn backspace() {
        let microwave = Microwave(26);
        assert_eq!(*microwave.backspace(), 2);
        assert_eq!(*microwave.backspace().backspace(), 0);
    }

    #[test]
    fn test_apply() {
        let microwave = Microwave::default();
        assert_eq!(*microwave, 0);
        let microwave = microwave.apply(Instruction::Append(1));
        assert_eq!(*microwave, 1);
        let microwave = microwave.apply(Instruction::Append(2));
        assert_eq!(*microwave, 12);
        let microwave = microwave.apply(Instruction::Append(3));
        assert_eq!(*microwave, 123);
        let microwave = microwave.apply(Instruction::Divide(2));
        assert_eq!(*microwave, 61);
        let microwave = microwave.apply(Instruction::Multiply(3));
        assert_eq!(*microwave, 183);
        let microwave = microwave.apply(Instruction::Replace(8, 7));
        assert_eq!(*microwave, 173);
        let microwave = microwave.apply(Instruction::Octal);
        assert_eq!(*microwave, 255);
        let microwave = microwave.apply(Instruction::Backspace);
        assert_eq!(*microwave, 25);
    }

    #[test]
    fn test_apply_all() {
        let instructions = Instructions(vec![
            Instruction::Append(1),     // 1
            Instruction::Append(2),     // 12
            Instruction::Append(3),     // 123
            Instruction::Divide(2),     // 61
            Instruction::Multiply(3),   // 183
            Instruction::Replace(8, 7), // 173
            Instruction::Octal,         // 255
            Instruction::Backspace,     // 25
        ]);

        assert_eq!(*Microwave::default().apply_each(&instructions), 25)
    }

    #[test]
    fn test_every_combination_of() {
        let instructions = Instructions(vec![
            Instruction::Append(1),
            Instruction::Append(2),
            Instruction::Append(3),
        ]);
        let combinations = instructions.every_combination_of(2);
        assert_eq!(combinations.len(), 12);
        assert!(combinations.contains(&Instructions(vec![Instruction::Append(1),])));
        assert!(combinations.contains(&Instructions(vec![Instruction::Append(2),])));
        assert!(combinations.contains(&Instructions(vec![Instruction::Append(3),])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(1),
            Instruction::Append(2),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(2),
            Instruction::Append(1),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(1),
            Instruction::Append(3),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(3),
            Instruction::Append(1),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(2),
            Instruction::Append(3),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(3),
            Instruction::Append(2),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(1),
            Instruction::Append(1),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(2),
            Instruction::Append(2),
        ])));
        assert!(combinations.contains(&Instructions(vec![
            Instruction::Append(3),
            Instruction::Append(3),
        ])));
    }

    #[test]
    fn test_parse_instruction() {
        let (_remaining, instruction) = parse_instruction("[3]").unwrap();
        assert_eq!(instruction, Instruction::Append(3));

        let (_remaining, instruction) = parse_instruction("[*4]").unwrap();
        assert_eq!(instruction, Instruction::Multiply(4));

        let (_remaining, instruction) = parse_instruction("[/5]").unwrap();
        assert_eq!(instruction, Instruction::Divide(5));

        let (_remaining, instruction) = parse_instruction("[1->2]").unwrap();
        assert_eq!(instruction, Instruction::Replace(1, 2));

        let (_remaining, instruction) = parse_instruction("[oct]").unwrap();
        assert_eq!(instruction, Instruction::Octal);

        let (_remaining, instruction) = parse_instruction("[bksp]").unwrap();
        assert_eq!(instruction, Instruction::Backspace);
    }

    #[test]
    fn test_parse_instructions() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let instructions = parse_instructions(input).unwrap().1;
        assert_eq!(
            instructions,
            Instructions(vec![
                Instruction::Append(9),
                Instruction::Multiply(9),
                Instruction::Divide(2),
                Instruction::Replace(1, 9),
                Instruction::Octal,
                Instruction::Backspace,
            ])
        )
    }

    #[test]
    fn test_screen_limit() {
        let microwave = Microwave(4096);
        let microwave = microwave.apply(Instruction::Multiply(2));
        assert_eq!(*microwave, 8192);
        let microwave = microwave.apply(Instruction::Multiply(2));
        assert_eq!(*microwave, 8192);
    }

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(AdventPuzzle::part1(input), "4268");
    }

    #[test]
    fn test_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(AdventPuzzle::part2(input), "35332647");
    }
}
