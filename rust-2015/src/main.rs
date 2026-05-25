#![allow(dead_code)]

mod solutions;

use clap::Parser;
use std::fs;
use std::io::ErrorKind;

// env_logger::init();

fn main() -> std::io::Result<()> {
    // Enable logging
    env_logger::init();

    let args = Args::parse();

    if args.init {
        // TODO Rework this, rather have two files one for the sample and one for the input.
        fs::create_dir("data").expect("Couldn't create data path");
        let mut i = 1;
        while i <= 25 {
            let path = format!("data/day_{:02}.txt", i);
            let file_result = fs::write(path, "");
            match file_result {
                Ok(file) => file,
                Err(error) => match error.kind() {
                    ErrorKind::AlreadyExists => println!("{}File Already Exists, skipping", error),
                    _ => panic!("Unexpected error {}", error),
                },
            }
            i += 1;
        }
    } else if args.each {
        run_day_01();
        run_day_02();
        run_day_03();
        run_day_04();
        run_day_05();
        run_day_06();
        run_day_07();
        run_day_08();
        run_day_09();
        run_day_10();
        run_day_11();
        run_day_12();
        run_day_13();
        run_day_14();
        run_day_15();
        run_day_16();
        run_day_17();
        run_day_18();
        run_day_19();
        run_day_20();
        run_day_21();
        run_day_22();
        run_day_23();
        run_day_24();
        run_day_25();
        return Ok(()); //Exit early
    } else {
        match args.day {
            1 => run_day_01(),
            2 => run_day_02(),
            3 => run_day_03(),
            4 => run_day_04(),
            5 => run_day_05(),
            6 => run_day_06(),
            7 => run_day_07(),
            8 => run_day_08(),
            9 => run_day_09(),
            10 => run_day_10(),
            11 => run_day_11(),
            12 => run_day_12(),
            13 => run_day_13(),
            14 => run_day_14(),
            15 => run_day_15(),
            16 => run_day_16(),
            17 => run_day_17(),
            18 => run_day_18(),
            19 => run_day_19(),
            20 => run_day_20(),
            21 => run_day_21(),
            22 => run_day_22(),
            23 => run_day_23(),
            24 => run_day_24(),
            25 => run_day_25(),
            _ => println!("Did not find a matching day"),
        }
    } // TODO For some reason on Linux, the last of the input is a new line.
    Ok(())
}

/// Advent of Code Runner
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Day of advent of code to run
    #[arg(short, long, default_value_t = 1)]
    day: i32,
    /// Initialize the data files needed for advent of code
    #[arg(short, long, default_value_t = false)]
    init: bool,
    /// Runs every solution
    #[arg(short, long, default_value_t = false)]
    each: bool,
}

/// Standard function type of a Advent of Code problem function
type AocFnPtr = fn(&str) -> i32;

fn day_boilerplate(input_path: &str, problem_1: AocFnPtr, problem_2: AocFnPtr) {
    let input = fs::read_to_string(input_path).expect("Data file doesn't exist!");
    let mut output = problem_1(&input);
    println!("Part 1: The count is: {output}");
    output = problem_2(&input);
    println!("Part 2: The count is: {output}");
}

fn run_day_01() {
    println!("Day 1");
    day_boilerplate(
        "data/day_01.txt",
        solutions::day_01::problem1,
        solutions::day_01::problem2,
    );
}

fn run_day_02() {
    println!("Day 2");
    day_boilerplate(
        "data/day_02.txt",
        solutions::day_02::problem1,
        solutions::day_02::problem2,
    );
}

fn run_day_03() {
    println!("Day 3");
    day_boilerplate(
        "data/day_03.txt",
        solutions::day_03::problem1,
        solutions::day_03::problem2,
    );
}

fn run_day_04() {
    println!("Day 4");
    day_boilerplate(
        "data/day_04.txt",
        solutions::day_04::problem1,
        solutions::day_04::problem2,
    );
}

fn run_day_05() {
    println!("Day 5");
    day_boilerplate(
        "data/day_05.txt",
        solutions::day_05::problem1,
        solutions::day_05::problem2,
    );
}

fn run_day_06() {
    println!("Day 6");
    day_boilerplate(
        "data/day_06.txt",
        solutions::day_06::problem1,
        solutions::day_06::problem2,
    );
}

fn run_day_07() {
    println!("Day 7");
    day_boilerplate(
        "data/day_07.txt",
        solutions::day_07::problem1,
        solutions::day_07::problem2,
    );
}

fn run_day_08() {
    println!("Day 8");
    day_boilerplate(
        "data/day_08.txt",
        solutions::day_08::problem1,
        solutions::day_08::problem2,
    );
}

fn run_day_09() {
    println!("Day 9");
    day_boilerplate(
        "data/day_09.txt",
        solutions::day_09::problem1,
        solutions::day_09::problem2,
    );
}

fn run_day_10() {
    unimplemented!("Day 10 is not implented yet");
}

fn run_day_11() {
    unimplemented!("Day 11 is not implented yet");
}

fn run_day_12() {
    unimplemented!("Day 12 is not implented yet");
}
fn run_day_13() {
    unimplemented!("Day 13 is not implented yet");
}
fn run_day_14() {
    unimplemented!("Day 14 is not implented yet");
}
fn run_day_15() {
    unimplemented!("Day 15 is not implented yet");
}
fn run_day_16() {
    unimplemented!("Day 16 is not implented yet");
}
fn run_day_17() {
    unimplemented!("Day 17 is not implented yet");
}
fn run_day_18() {
    unimplemented!("Day 18 is not implented yet");
}
fn run_day_19() {
    unimplemented!("Day 19 is not implented yet");
}
fn run_day_20() {
    unimplemented!("Day 20 is not implented yet");
}
fn run_day_21() {
    unimplemented!("Day 21 is not implented yet");
}
fn run_day_22() {
    unimplemented!("Day 22 is not implented yet");
}
fn run_day_23() {
    unimplemented!("Day 23 is not implented yet");
}
fn run_day_24() {
    unimplemented!("Day 24 is not implented yet");
}
fn run_day_25() {
    unimplemented!("Day 25 is not implented yet");
}
