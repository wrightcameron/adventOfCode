use log::debug;
use regex::Regex;

/// Solution to Advent of Code Problem 1
pub fn problem1(input: &String) -> i32 {
    let regex_mul = r"(mul\(\d{0,9},\d{0,9}\))";
    let re = Regex::new(regex_mul).expect("Input file empty");
    let mut total = 0;
    for i in re.captures_iter(input) {
        let op = &i[1];
        println!("{}", op);
        let numbers = &op[4..op.len()-1]
    }
    //dbg!(captures);
    //let instructions = captures.iter().map(| x | {
    //    x.unwrap().as_str()
    //}).collect::<Vec<&str>>();
    //dbg!(instructions); 
    
    // let instructions: Vec<String> = input.lines().map(| lines | {
    //    let const regex_mul = r"(mul\([^()!*\s]*\))"
    //    let re = Regex::new(regex_mul).unwrap();
    //    let captures = re.captures()
    //})
    0
}

/// Solution to Advent of Code Problem 2
pub fn problem2(input: &String) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use serde_json;
    use std::fs;

    #[derive(Deserialize, Debug)]
    struct Solution {
        id: String,
        first: i64,
        second: i64,
    }

    fn get_solution(day: String, problem: i8) -> i64 {
        let json_string =
            fs::read_to_string("data/solutions.json").expect("JSON file doesn't exist!");
        let json: Vec<Solution> =
            serde_json::from_str(&json_string).expect("JSON was not well-formatted");
        let solution = json.iter().find(|x| x.id == day).unwrap();
        return if problem == 1 {
            solution.first
        } else {
            solution.second
        };
    }

    //Arrange
    //Act
    //Assert

    #[test]
    fn test_problem1() {
        // Sample
        let input =
            fs::read_to_string("data/sample/day_03.txt").expect("Data file doesn't exist!");
        let expected = 161;
        assert_eq!(problem1(&input), expected);
        //Actual
        let input = fs::read_to_string("data/day_03.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day01".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        // Sample
        let input =
            fs::read_to_string("data/sample/day_03.txt").expect("Data file doesn't exist!");
        let expected = 31;
        assert_eq!(problem2(&input), expected);
        //Actual
        let input = fs::read_to_string("data/day_03.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day01".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }

}
