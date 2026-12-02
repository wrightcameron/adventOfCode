const ROYGBV: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

/// Solution to Advent of Code Problem 1
///
/// * `input` - input Text
pub fn problem1(input: &str) -> i32 {
    //Collect all the numbers in a vec of numbers and sort it.
    let waypoints: Vec<char> = input.chars().collect();
    let mut starting_waypoint = 'r';
    let mut distance_traveled = 0;
    for i in waypoints {
        // New line means were at the end, end it
        if i == '\n' {
            break;
        }
        distance_traveled += next_waypoint_travel(starting_waypoint, i);
        starting_waypoint = i;
    }
    distance_traveled
}

/// Solution to Advent of Code Problem 2
///
/// * `input` - input Text
pub fn problem2(input: &str) -> i32 {
    // Get input
    let waypoints: Vec<char> = input.chars().collect();
    let greedy_roygbv: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];
    let subset_roygbv: Vec<char> = greedy_roygbv
        .iter()
        .filter(|x| waypoints.contains(x))
        .cloned()
        .collect();
    let mut distance = count_duplicate_distance(waypoints);
    let mut waypoint = 'r';
    for i in subset_roygbv {
        // New line means were at the end, end it
        if i == '\n' {
            break;
        }
        distance += next_waypoint_travel(waypoint, i);
        waypoint = i;
    }
    // Could sort, then count duplicates as 6
    // Remove duplicates, just run the final algorithem to find the remaining distance
    distance
}

fn count_duplicate_distance(waypoints: Vec<char>) -> i32 {
    let mut distance = 0;
    for i in ROYGBV {
        let count = waypoints.iter().filter(|x| **x == i).count();
        if count > 1 {
            distance += (count - 1) * 6;
        }
    }
    distance.try_into().unwrap()
}

fn next_waypoint_travel(current_waypoint: char, next_waypoint: char) -> i32 {
    let current_index = match current_waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    };
    let next_index = match next_waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    };
    let mut travel = (next_index - current_index) % 6;
    if travel == 0 {
        travel = 6;
    } else if travel < 0 {
        travel += 6;
    }
    travel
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
    fn test_waypoint_travel() {
        assert_eq!(next_waypoint_travel('r', 'o'), 1);
        assert_eq!(next_waypoint_travel('o', 'b'), 3);
        assert_eq!(next_waypoint_travel('b', 'b'), 6);
        assert_eq!(next_waypoint_travel('b', 'v'), 1);
        assert_eq!(next_waypoint_travel('v', 'b'), 5);
    }

    #[test]
    fn test_count_duplicate_distance() {
        assert_eq!(
            count_duplicate_distance(vec!['r', 'r', 'b', 'b', 'y', 'y']),
            18
        );
    }

    #[test]
    fn test_problem1() {
        // Sample
        let input = "obbvb";
        let expected = 16;
        assert_eq!(problem1(&input), expected);
        let input = "roygbv";
        let expected = 11;
        assert_eq!(problem1(&input), expected);
        let input = "vbgyor";
        let expected = 30;
        assert_eq!(problem1(&input), expected);
        let input = "vvvvvv";
        let expected = 35;
        assert_eq!(problem1(&input), expected);
        // Actual
        let input = fs::read_to_string("data/day_02.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day02".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        // Sample
        let input = "rybryb";
        let expected = 32;
        assert_eq!(problem2(&input), expected);
        let input = "vrvbvg";
        let expected = 33;
        assert_eq!(problem2(&input), expected);
        let input = "groovyyoyo";
        let expected = 55;
        assert_eq!(problem2(&input), expected);
        let input = "roygbvroygbvroygbv";
        let expected = 103;
        assert_eq!(problem2(&input), expected);
        // Actual
        let input = fs::read_to_string("data/day_02.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day02".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }
}
