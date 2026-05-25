type Coord = (i32, i32);

fn update_coord_on_symbol(symbol: char, coord: &mut Coord) {
    match symbol {
        '^' => coord.1 += 1,
        '>' => coord.0 += 1,
        'v' => coord.1 -= 1,
        '<' => coord.0 -= 1,
        _ => panic!("Not recognized symbol"),
    };
}

/// Problem 1,
pub fn problem1(input: &str) -> i32 {
    input
        .lines()
        .map(|line| {
            let mut coordinates: Coord = (0, 0);
            // Keep track of every unique house coords Santa visits
            let mut house_coordinates: Vec<Coord> = vec![coordinates];
            for i in line.chars() {
                update_coord_on_symbol(i, &mut coordinates);
                // If the house isn't seen, add it too collection
                if !house_coordinates.contains(&coordinates) {
                    house_coordinates.push(coordinates);
                }
            }
            // Get total unique house coords
            house_coordinates.len() as i32
        })
        // For every line sum up all unique house coords
        .sum()
}

/// Problem 2,
pub fn problem2(input: &str) -> i32 {
    input
        .lines()
        .map(|line| {
            let mut coordinates: Coord = (0, 0);
            // let mut unique_houses = 0;
            let mut house_coordinates: Vec<Coord> = vec![coordinates];
            // Santa takes coord that are even
            let santa_directions = line
                .chars()
                .enumerate()
                .filter(|&(i, _)| i % 2 == 0)
                .map(|(_, e)| e)
                .collect::<Vec<char>>();
            // Robo Santa takes coord that are odd
            let robot_santa_directions = line
                .chars()
                .enumerate()
                .filter(|&(i, _)| i % 2 != 0)
                .map(|(_, e)| e)
                .collect::<Vec<char>>();
            for i in santa_directions {
                update_coord_on_symbol(i, &mut coordinates);
                if !house_coordinates.contains(&coordinates) {
                    house_coordinates.push(coordinates);
                }
            }
            coordinates = (0, 0);
            //Duplicate presents can go to the same houses from Santa, so use same collection
            for i in robot_santa_directions {
                update_coord_on_symbol(i, &mut coordinates);
                if !house_coordinates.contains(&coordinates) {
                    house_coordinates.push(coordinates);
                }
            }
            house_coordinates.len() as i32
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::get_solution;
    use std::fs;

    #[test]
    fn test_problem1() {
        // Sample
        let input = ">";
        let expected = 2;
        assert_eq!(problem1(input), expected);
        let input = "^>v<";
        let expected = 4;
        assert_eq!(problem1(input), expected);
        let input = "^v^v^v^v^v";
        let expected = 2;
        assert_eq!(problem1(input), expected);
        //Actual
        let input = fs::read_to_string("data/day_03.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day03".to_string(), 1);
        assert_eq!(problem1(&input) as i64, expected);
    }

    #[test]
    fn test_problem2() {
        // Sample
        let input = "^v";
        let expected = 3;
        assert_eq!(problem2(input), expected);
        let input = "^>v<";
        let expected = 3;
        assert_eq!(problem2(input), expected);
        let input = "^v^v^v^v^v";
        let expected = 11;
        assert_eq!(problem2(input), expected);
        //Actual
        let input = fs::read_to_string("data/day_03.txt").expect("Data file doesn't exist!");
        let expected = get_solution("day03".to_string(), 2);
        assert_eq!(problem2(&input) as i64, expected);
    }
}
