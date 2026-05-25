use md5::{Digest, Md5};

fn leading_five_hash(input: &str) -> bool {
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    let hash = hasher.finalize();
    // Hex is 4 bits, u8 is a byte, which is 2 Hex
    // So we compare the first 3 bytes to compare the first 6 hex
    hash[0] == 0 && hash[1] == 0 && hash[2] <= 16
}

fn leading_six_hash(input: &str) -> bool {
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    let hash = hasher.finalize();
    hash[0] == 0 && hash[1] == 0 && hash[2] == 0
}

/// Problem 1,
pub fn problem1(input: &str) -> i32 {
    let mut index = 0;
    loop {
        let msg = format!("{}{}", input.trim(), index);
        if leading_five_hash(&msg) {
            break;
        } else {
            index += 1;
        }
    }
    index
}

/// Problem 2,
pub fn problem2(input: &str) -> i32 {
    let mut index = 0;
    loop {
        let msg = format!("{}{}", input.trim(), index);
        if leading_six_hash(&msg) {
            break;
        } else {
            index += 1;
        }
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::get_solution;
    use std::fs;

    #[test]
    fn test_problem1() {
        // Sample
        let input = "abcdef";
        let expected = 609043;
        assert_eq!(problem1(input), expected);
        let input = "pqrstuv";
        let expected = 1048970;
        assert_eq!(problem1(input), expected);
        //Actual
        let input = fs::read_to_string("data/day_04.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day04".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        //Actual
        let input = fs::read_to_string("data/day_04.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day04".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }
}
