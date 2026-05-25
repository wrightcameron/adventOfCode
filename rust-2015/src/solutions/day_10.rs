
fn look_and_say(input: &str) -> String {
    let mut sequence: Vec<char> = Vec::new();
    if input.len() == 1 {
        sequence.push(char::from_digit(1, 10).unwrap());
        sequence.push(input.chars().nth(0).unwrap());
    } else {
        let mut current = input.chars().nth(0).unwrap();
        let mut count = 1;
        for char in input.chars().skip(1) {
            if current != char {
                // Save old Sequence to new string
                sequence.push(char::from_digit(count, 10).unwrap());
                sequence.push(current);
                // Start new sequence
                current = char;
                count = 1;
            } else {
                count += 1;
            }
        }
        sequence.push(char::from_digit(count, 10).unwrap());
        sequence.push(current);
    }
    sequence.iter().cloned().collect::<String>()
}

fn look_and_say_iterations(input: &str, count: i32) -> String {
    let mut temp = input.to_string();
    for _ in 0..count {
        temp = look_and_say(&temp);
    }
    temp
}

/// Problem 1,
pub fn problem1(input: &str) -> i32 {
    look_and_say_iterations(&input, 40).len() as i32
}

/// Problem 2,
pub fn problem2(input: &str) -> i32 {
    look_and_say_iterations(&input, 50).len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::get_solution;
    use std::fs;

    #[test]
    fn test_look_and_say() {
        let input = "1";
        let expected = "11";
        assert_eq!(look_and_say(&input), expected);
        let input = "11";
        let expected = "21";
        assert_eq!(look_and_say(&input), expected);
        let input = "21";
        let expected = "1211";
        assert_eq!(look_and_say(&input), expected);
        let input = "1211";
        let expected = "111221";
        assert_eq!(look_and_say(&input), expected);
        let input = "111221";
        let expected = "312211";
        assert_eq!(look_and_say(&input), expected);
    }

    #[test]
    fn test_look_and_say_iterations() {
        let input = "1";
        let expected = "312211";
        assert_eq!(look_and_say_iterations(&input, 5), expected);
    }

    #[test]
    fn test_problem1() {
        //Actual
        let input = fs::read_to_string("data/day_10.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day10".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        //Actual
        let input = fs::read_to_string("data/day_10.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day10".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }
}
