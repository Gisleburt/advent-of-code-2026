use crate::solution::Solution;
use std::cmp::Reverse;
use std::collections::HashMap;

pub struct AdventPuzzle;

impl AdventPuzzle {
    fn input_to_tuple_vec(input: &str) -> Vec<(usize, usize)> {
        // Create a Vec of tuples where the first element is value and the second is count
        input
            .lines()
            // str to usize
            .map(|line| line.parse().unwrap())
            // create a hashmap to count entries
            .fold(HashMap::new(), |mut acc, cur| {
                *acc.entry(cur).or_insert(0) += 1;
                acc
            })
            // convert to vec of tuples
            .into_iter()
            .collect()
    }

    fn first_three_to_product_string(values: &[(usize, usize)]) -> String {
        // get just the values, take the top 3, multiply together
        values
            .iter()
            .map(|v| v.0)
            .take(3)
            .product::<usize>()
            .to_string()
    }
}

impl Solution for AdventPuzzle {
    fn part1(input: &str) -> String {
        let mut numbers = Self::input_to_tuple_vec(input);

        // sort the vec by count descending
        numbers.sort_by_key(|a| Reverse(a.1));

        Self::first_three_to_product_string(&numbers)
    }

    fn part2(input: &str) -> String {
        // Create a Vec of tuples where the first element is value and the second is count
        let mut numbers = Self::input_to_tuple_vec(input);

        // sort the vec by count ascending
        numbers.sort_by_key(|a| a.1);

        Self::first_three_to_product_string(&numbers)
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

    #[test]
    fn test_part2() {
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
        assert_eq!(AdventPuzzle::part2(input), "193050");
    }
}
