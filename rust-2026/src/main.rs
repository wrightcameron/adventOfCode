#![allow(dead_code)]

mod solutions;

use clap::Parser;
use std::fs;
use std::io::ErrorKind;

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

fn main() -> std::io::Result<()> {
    // Enable logging
    env_logger::init();

    let args = Args::parse();

    if args.init {
        // TODO Rework this, rather have two files one for the sample and one for the input.
        fs::create_dir("data").expect("Couldn't create data path");
        let mut i = 1;
        while i <= 25 {
            //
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
            _ => println!("Did not find a matching day"),
        }
    }
    Ok(())
}

fn run_day_01() {
    let input = fs::read_to_string("data/day_01.txt").expect("Data file doesn't exist!");
    let mut output = solutions::day_01::problem1(&input);
    println!("Part 1: The count is: {output}");
    output = solutions::day_01::problem2(&input);
    println!("Part 2: The count is: {output}");
}

fn run_day_02() {
    let input = fs::read_to_string("data/day_02.txt").expect("Data file doesn't exist!");
    let mut output = solutions::day_01::problem1(&input);
    println!("Part 1: The count is: {output}");
    output = solutions::day_01::problem2(&input);
    println!("Part 2: The count is: {output}");
}

fn run_day_03() {
    println!("Day 3 is not implented yet");
}

fn run_day_04() {
    println!("Day 4 is not implented yet");
}

fn run_day_05() {
    println!("Day 5 is not implented yet");
}

fn run_day_06() {
    println!("Day 6 is not implented yet");
}

fn run_day_07() {
    println!("Day 7 is not implented yet");
}

fn run_day_08() {
    println!("Day 8 is not implented yet");
}

fn run_day_09() {
    println!("Day 9 is not implented yet");
}

fn run_day_10() {
    println!("Day 10 is not implented yet");
}

fn run_day_11() {
    println!("Day 11 is not implented yet");
}

fn run_day_12() {
    println!("Day 12 is not implented yet");
}
