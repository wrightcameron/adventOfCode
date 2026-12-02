use std::collections::HashSet;

/// Solution to Advent of Code Problem 1
///
/// * `input` - input Text
pub fn problem1(input: &str) -> i32 {
    //Collect all the numbers in a vec of numbers and sort it.
    let input_vec: Vec<i32> = input
        .lines()
        .map(|x| x.parse().unwrap())
        .collect::<Vec<i32>>();
    let results = get_counts_of_ids(input_vec);
    results[results.len() - 3..].iter().map(|x| x.0).product()
}

/// Solution to Advent of Code Problem 2
///
/// * `input` - input Text
pub fn problem2(input: &str) -> i32 {
    //Collect all the numbers in a vec of numbers and sort it.
    let input_vec: Vec<i32> = input
        .lines()
        .map(|x| x.parse().unwrap())
        .collect::<Vec<i32>>();
    let results = get_counts_of_ids(input_vec);
    results[0..3].iter().map(|x| x.0).product()
}

fn get_counts_of_ids(mut id_list: Vec<i32>) -> Vec<(i32, usize)> {
    id_list.sort();
    let unique: HashSet<_> = id_list.iter().collect();
    let mut id_counts: Vec<(i32, usize)> = Vec::new();
    for i in unique {
        let count = id_list.iter().filter(|x| *x == i).count();
        id_counts.push((*i, count));
    }

    id_counts.sort_by_key(|a| a.1);
    id_counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::get_solution;
    use std::fs;

    //Arrange
    //Act
    //Assert

    #[test]
    fn test_problem1() {
        // Sample
        let input = fs::read_to_string("data/sample/day_01.txt").expect("Data file doesn't exist!");
        let expected = 186276;
        assert_eq!(problem1(&input), expected);
        // Actual
        let input = fs::read_to_string("data/day_01.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day01".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        // Sample
        let input = fs::read_to_string("data/sample/day_01.txt").expect("Data file doesn't exist!");
        let expected = 193050;
        assert_eq!(problem2(&input), expected);
        // Actual
        // 5464 is too low
        // 6122 is too high
        let input = fs::read_to_string("data/day_01.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day01".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }
}
