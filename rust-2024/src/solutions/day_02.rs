use log::debug;

/// Solution to Advent of Code Problem 1
pub fn problem1(input: &String) -> i32 {
    let reports: Vec<bool> = input
        .lines()
        .map(| line | {
            let report: Vec<i32> = line.split(" ").map(| x | x.parse().unwrap()).collect::<Vec<i32>>();
            let safe = is_safe( &report.to_vec() );
            safe
        }).collect::<Vec<bool>>();
    reports.iter().filter(| &i | *i == true).count().try_into().unwrap()
}

/// Solution to Advent of Code Problem 2
pub fn problem2(input: &String) -> i32 {
   let reports: Vec<bool> = input
        .lines()
        .map(| line | {
            let report: Vec<i32> = line.split(" ").map(| x | x.parse().unwrap()).collect::<Vec<i32>>();
            let safe = is_safe_tolerant( &report.to_vec() );
            safe
        }).collect::<Vec<bool>>();
    reports.iter().filter(| &i | *i == true).count().try_into().unwrap() 
}

fn is_safe_tolerant(report: &Vec<i32>) -> bool {
    let mut report_safety: Vec<bool> = vec![];
    
    let mut previous_value = report[0];
    let is_increasing = increasing(report[0], report[1]);
    report_safety.push( safe_difference(report[0], report[1]) );
    previous_value = report[1];
    for i in report.into_iter().skip(2) {
        if is_increasing == increasing(previous_value, *i) && safe_difference(previous_value, *i) {
            report_safety.push( true );
            previous_value = *i;
            continue;
        } else {
            report_safety.push( false );
        }
    }
    //println!("{:?}", report_safety);
    if report_safety.iter().any(| x | *x == false ) {
        println!("{:?}", report_safety); 
        if report_safety.iter().filter(| &i | *i == false).count() == 1 {
            println!("True");
            return true;
        }
        else {
            println!("False");
            return false;
        }
    }
    true
}

fn is_safe(report: &Vec<i32>) -> bool {
    let mut previous_value = report[0];
    let is_increasing = increasing(report[0], report[1]); 
    if ! safe_difference(report[0], report[1]) {
        return false;
    }
    previous_value = report[1];
    for i in report.into_iter().skip(2) {
        debug!("Current value {i}");
        debug!("Broken Increasing? {} ", is_increasing == increasing(previous_value, *i));
        debug!("Safe Difference? {} ", safe_difference(previous_value, *i));
        if is_increasing == increasing(previous_value, *i) && safe_difference(previous_value, *i) {
            previous_value = *i;
            continue;
        } else {
            return false;
        }
        println!("-----");
    }
    true
}

fn increasing(first_value: i32, second_value: i32) -> bool {
    first_value - second_value > 0
}

fn safe_difference(first_value: i32, second_value: i32) -> bool {
    let absolute_diff = (first_value - second_value).abs();
    absolute_diff >= 1 && absolute_diff <= 3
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
            fs::read_to_string("data/sample/day_02.txt").expect("Data file doesn't exist!");
        let expected = 2;
        assert_eq!(problem1(&input), expected);
        //Actual
        let input = fs::read_to_string("data/day_02.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day02".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        // Sample
        let input =
            fs::read_to_string("data/sample/day_02.txt").expect("Data file doesn't exist!");
        let expected = 4;
        assert_eq!(problem2(&input), expected);
        //Actual
        let input = fs::read_to_string("data/day_02.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day02".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }

}
