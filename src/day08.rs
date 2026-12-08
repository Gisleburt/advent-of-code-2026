use crate::solution::Solution;
use derive_more::Deref;
use nom::character::complete::{alphanumeric1, digit1, newline};
use nom::sequence::tuple;
use nom::{IResult, Parser};
use nom_supreme::ParserExt;
use nom_supreme::tag::complete::tag;

#[derive(Debug, PartialEq, Eq, Clone)]
struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl Parameters {
    fn parse_seed(input: &str) -> IResult<&str, String> {
        tag("Seed: ")
            .precedes(alphanumeric1)
            .map(String::from)
            .parse(input)
    }
    fn parse_start(input: &str) -> IResult<&str, usize> {
        tag("Password start: ")
            .precedes(digit1)
            .map_res(str::parse)
            .parse(input)
    }
    fn parse_length(input: &str) -> IResult<&str, usize> {
        tag("Password length: ")
            .precedes(digit1)
            .map_res(str::parse)
            .parse(input)
    }

    fn parser(input: &str) -> Self {
        // This sucked
        let (_, (seed, _, start, _, length)) = tuple((
            Self::parse_seed,
            newline,
            Self::parse_start,
            newline,
            Self::parse_length,
        ))(input)
        .unwrap();

        Parameters {
            seed,
            start,
            length,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Deref)]
struct ExtendedString(String);

impl ExtendedString {
    fn from_parameters(parameters: &Parameters) -> Self {
        let min_length = parameters.start + parameters.length;

        // This will definitely cause at least one reallocation, but we don't know how big that
        // reallocation will be so🤷🏻‍♂️
        let mut string = String::with_capacity(min_length);

        string.push_str(&parameters.seed);

        for i in 0.. {
            if string.len() >= min_length {
                break;
            }
            // Feels like this _should_ be doable without allocating
            let part: String = string[i..(i + i + 1)].chars().rev().collect();
            string.push_str(&part);
        }

        Self(string)
    }

    fn get_password(&self, parameters: &Parameters) -> String {
        let start = parameters.start - 1;
        let end = parameters.start + parameters.length - 1;
        self[start..end].to_string()
    }

    const fn password_enhancer() -> usize {
        // If this was a string, it'd be 100TB
        100_000_000_000_000
    }

    fn optimised_password_finder(parameters: &Parameters) -> String {
        // We know the string grows with each step so the _theoretical_ limit of the string is
        // whatever it would take to get to the password_enhancer number
        let max_size_needed = parameters.start + Self::password_enhancer() + parameters.length;
        let mut current_length = parameters.seed.len();
        let mut step = 1;
        let steps = loop {
            current_length += step;
            if current_length >= max_size_needed {
                break step;
            }
            step += 1;
        };
        dbg!(steps);

        panic!("whoa there");
    }
}

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let parameters = Parameters::parser(input);
        let string = ExtendedString::from_parameters(&parameters);
        string.get_password(&parameters)
    }

    fn part2(input: &str) -> String {
        let mut parameters = Parameters::parser(input);
        ExtendedString::optimised_password_finder(&parameters)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parameters_parser() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        let parameters = Parameters::parser(input);
        assert_eq!(
            parameters,
            Parameters {
                seed: "abcde".to_string(),
                start: 60,
                length: 8,
            }
        );
    }

    #[test]
    fn test_extended_string_from_parameters() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        let parameters = Parameters::parser(input);
        let string = ExtendedString::from_parameters(&parameters);
        assert_eq!(
            *string,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }

    #[test]
    fn test_part1() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(AdventPuzzle::part1(input), "dceacbed");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(AdventPuzzle::part2(input), "edebcaac");
    }
}
