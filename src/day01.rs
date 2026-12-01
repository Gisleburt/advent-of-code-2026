use crate::solution::Solution;
use std::collections::HashMap;

pub struct AdventPuzzle;

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        // Create a Vec of tuples where the first element is value and the second is count
        let mut numbers: Vec<_> = input
            .lines()
            // str to usize
            .map(|line| line.parse::<usize>().unwrap())
            // create a hashmap to count entries
            .fold(HashMap::new(), |mut acc, cur| {
                *acc.entry(cur).or_insert(0_usize) += 1;
                acc
            })
            // convert to vec of tuples
            .into_iter()
            .collect();
        // sort the vec by count
        numbers.sort_by(|a, b| b.1.cmp(&a.1));

        // get just the values, take the top 3, multiply together
        numbers
            .iter()
            .map(|v| v.0)
            .take(3)
            .product::<usize>()
            .to_string()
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
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(AdventPuzzle::part1(input), "186276");
    }

    #[ignore]
    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(AdventPuzzle::part2(input), "");
    }
}
