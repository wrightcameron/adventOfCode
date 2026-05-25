use core::iter::Iterator;

use regex::Regex;

/// Problem 1,
pub fn problem1(input: &str) -> i32 {
    input
        .lines()
        .map(|line| disallowed_strings(line) && three_vowels(line) && duplicate_letter(line))
        .filter(|x| *x)
        .collect::<Vec<bool>>()
        .len() as i32
}

/// Use Regex to count the vowels in string
fn three_vowels(input: &str) -> bool {
    let re = Regex::new(r"[aeiou]").unwrap();
    let count = re.find_iter(input).count();
    count >= 3
}

fn duplicate_letter(input: &str) -> bool {
    let mut current_char = input.chars().next().unwrap();
    for c in input.chars().skip(1) {
        if c == current_char {
            return true;
        } else {
            current_char = c;
        }
    }
    false
}

fn disallowed_strings(input: &str) -> bool {
    let re = Regex::new(r"ab|cd|pq|xy").unwrap();
    let count = re.find_iter(input).count();
    count == 0
}

/// Problem 2,
pub fn problem2(input: &str) -> i32 {
    input
        .lines()
        .map(|line| non_overlapping_duplicate_letters(line) && one_wide_repeating_letter(line))
        .filter(|x| *x)
        .collect::<Vec<bool>>()
        .len() as i32
}

fn non_overlapping_duplicate_letters(input: &str) -> bool {
    let byte_input = input.as_bytes();
    byte_input.windows(2).enumerate().any(|(i, pair)|
        // Find the last occurence of the pattern in the string.
        input.rfind(str::from_utf8(pair).unwrap())
        // And make sure it's not sharing characters.
        .map(|index| index > i+1).unwrap_or(false))
}

fn one_wide_repeating_letter(input: &str) -> bool {
    let byte_input = input.as_bytes();
    byte_input.windows(3).any(|window| window[0] == window[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::get_solution;
    use std::fs;

    #[test]
    fn test_problem1() {
        // Sample
        let input = "ugknbfddgicrmopn";
        let expected = 1;
        assert_eq!(problem1(input), expected);
        let input = "aaa";
        let expected = 1;
        assert_eq!(problem1(input), expected);
        let input = "jchzalrnumimnmhp";
        let expected = 0;
        assert_eq!(problem1(input), expected);
        let input = "haegwjzuvuyypxyu";
        let expected = 0;
        assert_eq!(problem1(input), expected);
        let input = "dvszwmarrgswjxmb";
        let expected = 0;
        assert_eq!(problem1(input), expected);
        //Actual
        let input = fs::read_to_string("data/day_05.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day05".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_non_overlapping_duplicate_letters() {
        let input = "xyxy";
        assert!(non_overlapping_duplicate_letters(input));
        let input = "aabcdefgaa";
        assert!(non_overlapping_duplicate_letters(input));
        let input = "aaa";
        assert!(!non_overlapping_duplicate_letters(input));
        let input = "xxyxx";
        assert!(non_overlapping_duplicate_letters(input));
    }

    #[test]
    fn test_one_wide_repeating_letter() {
        let input = "xyx";
        assert!(one_wide_repeating_letter(input));
        let input = "abcdefeghi";
        assert!(one_wide_repeating_letter(input));
        let input = "aaa";
        assert!(one_wide_repeating_letter(input));
        let input = "xxyxx";
        assert!(one_wide_repeating_letter(input));
    }

    #[test]
    fn test_problem2() {
        // Sample
        let input = "qjhvhtzxzqqjkmpb";
        let expected = 1;
        assert_eq!(problem2(input), expected);
        let input = "xxyxx";
        let expected = 1;
        assert_eq!(problem2(input), expected);
        let input = "uurcxstgmygtbstg";
        let expected = 0;
        assert_eq!(problem2(input), expected);
        let input = "ieodomkazucvgmuy";
        let expected = 0;
        assert_eq!(problem2(input), expected);
        //Actual
        let input = fs::read_to_string("data/day_05.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day05".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
        // Not 77
    }
}
