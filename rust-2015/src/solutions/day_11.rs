use convert_base::Convert;
use regex::Regex;
use std::u8;

fn shift_char(letter: char) -> char {
    (letter as u8 + 1 as u8) as char
}

fn letter_to_number(letter: char) -> u8 {
    letter as u8 - 97
}

fn number_to_letter(num: u8) -> char {
    (num + 97) as char
}

fn password_to_number(input: &str) -> Vec<u8> {
    input.chars().map(|x| letter_to_number(x)).collect()
    // let mut number = 0;
    // for (index, letter) in input.chars().enumerate() {
    //     number += 26_u32.pow(index as u32 - 1 ) + letter_to_number(letter)
    // }
    // number
}

fn number_to_password(number: u32) -> String {
    !todo!()
}

fn valid_password(passwd: &str) -> bool {
    straight_three_letters(passwd) && valid_letters(passwd) && double_sequence(passwd)
}

fn straight_three_letters(passwd: &str) -> bool {
    passwd
        .chars()
        .collect::<Vec<char>>()
        .windows(3)
        .any(|x| x[1] as i8 - x[0] as i8 == 1 && x[2] as i8 - x[1] as i8 == 1)
}

fn valid_letters(passwd: &str) -> bool {
    !passwd
        .chars()
        .collect::<Vec<char>>()
        .iter()
        .any(|x| *x == 'i' || *x == 'o' || *x == 'l')
}

fn double_sequence(passwd: &str) -> bool {
    let alphabet = (b'a'..=b'z')
        .map(|c| c as char) // Convert all to chars
        .filter(|c| c.is_alphabetic()) // Filter only alphabetic chars
        .collect::<Vec<_>>(); // Collect as Vec<char>
    let mut count = 0;
    for a in alphabet {
        let regex_str = format!(r"{a}{a}");
        let re = Regex::new(&regex_str).unwrap();
        count += re.find_iter(passwd).count();
    }
    count >= 2
}

/// Problem 1,
pub fn problem1(input: &str) -> String {
    let mut new_passwd = input.to_string();
    loop {
        if valid_password(&new_passwd) {
            break;
        }
        new_passwd.get(new_passwd.len());
        // Convert base 26 to base 10
        let mut numbers = password_to_number(&new_passwd);
        let mut sum: u32 = numbers.iter().map(|x| *x as u32).sum();
        sum += 1;
        let res = format_radix(sum, 25);
        println!("{res}");
        //let mut base = Convert::new(26, 10);
        // let output: u32 = base.convert::<u8,u8>(&numbers).iter().map(| x | *x as u32 ).sum();
        // println!("{:?}",output);
        // // Convert base 10 t0 base 26
        // let input = vec![output];
        // let mut base = Convert::new(10, 26);
        // let output: u32 = base.convert::<u32,u8>(&input).iter().map(| x | *x as u32 ).sum();
        // println!("{:?}",output);
        // number += 1;
        // new_passwd = number_to_passw    // #[test]
    }
    todo!()
}

fn format_radix(mut x: u32, radix: u32) -> String {
    let mut result = vec![];

    loop {
        let m = x % radix;
        x = x / radix;

        // will panic if you use a bad radix (< 2 or > 36).
        result.push(std::char::from_digit(m, radix).unwrap());
        if x == 0 {
            break;
        }
    }
    result.into_iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::get_solution;
    use std::fs;

    #[test]
    fn test_straight_three_letters() {
        let input = "hijklmmn";
        assert!(straight_three_letters(input));
        let input = "abbceffg";
        assert!(!straight_three_letters(input));
        let input = "abbcegjk";
        assert!(!straight_three_letters(input));
        let input = "abcdffaa";
        assert!(straight_three_letters(input));
        let input = "ghjaabcc";
        assert!(straight_three_letters(input));
    }

    #[test]
    fn test_invalid_letters() {
        let input = "hijklmmn";
        assert!(!valid_letters(input));
        let input = "abbceffg";
        assert!(valid_letters(input));
        let input = "abbcegjk";
        assert!(valid_letters(input));
        let input = "abcdffaa";
        assert!(valid_letters(input));
        let input = "ghjaabcc";
        assert!(valid_letters(input));
    }

    #[test]
    fn test_double_sequence() {
        let input = "hijklmmn";
        assert!(!double_sequence(input));
        let input = "abbceffg";
        assert!(double_sequence(input));
        let input = "abbcegjk";
        assert!(!double_sequence(input));
        let input = "abcdffaa";
        assert!(double_sequence(input));
        let input = "ghjaabcc";
        assert!(double_sequence(input));
    }

    // #[test]
    // fn test_letter_to_base26() {
    //     //Actual
    //     let input = 'a';
    //     let expected = 0;
    //     assert_eq!(letter_to_base26(input), expected);
    // }

    #[test]
    fn test_problem1() {
        // Sample
        // let input = "cba";
        // let expected = "";
        // assert_eq!(problem1(input), expected);
        let input = "abcdefgh";
        let expected = "abcdffaa";
        assert_eq!(problem1(input), expected);
        //Actual
        let input = fs::read_to_string("data/day_10.txt").expect("Data file doesn't exist!");
        let expected = "";
        assert_eq!(problem1(&input), expected);
    }

    // #[test]
    // fn test_problem2() {
    //     //Actual
    //     let input = fs::read_to_string("data/day_10.txt").expect("Data file doesn't exist!");
    //     let expected = get_solution("day10".to_string(), 2);
    //     assert_eq!(problem2(&input) as i64, expected);
    // }
}
