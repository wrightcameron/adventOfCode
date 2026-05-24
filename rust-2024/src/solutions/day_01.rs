use itertools::Itertools;

/// Solution to Advent of Code Problem 1
///
/// * `input` - input Text
pub fn problem1(input: &str) -> i32 {
	let pairs: Vec<(i32,i32)> = input.lines().map(| x | {
    let (mut left, mut right) = x.split_once(" ").unwrap();
    left.trim().parse().unwrap();
    right.trim().parse().unwrap();
    (left, right)
  });
  let mut right_vec: Vec<i32>;
  let mut left_vec: Vec<i32>;
  for (left, right) in pairs {
      right_vec.push(right);
      left_vec.push(left);
  }
  right_vec.sort();
  left_vec.sort();
  let it = left_vec.iter().interleave(right_vec);
  todo!()
}

/// Solution to Advent of Code Problem 2
///
/// * `input` - input Text
pub fn problem2(input: &str) -> i32 {
	todo!()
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
        let expected = 3;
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
        let expected = 6;
        assert_eq!(problem2(&input), expected);
        // Actual
        // 5464 is too low
        // 6122 is too high
        let input = fs::read_to_string("data/day_01.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day01".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }
}
