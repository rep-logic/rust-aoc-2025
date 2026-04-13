use clap::{Parser, Subcommand, ValueEnum};

use crate::{days::*, utils::read_lines};

mod days;
mod utils;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Parts {
    One,
    Two,
}

#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    days: DayCommand,
}

#[derive(Debug, Subcommand)]
enum DayCommand {
    Day {
        day: usize,
        #[arg(value_enum)]
        part: Parts,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.days {
        DayCommand::Day { day: 1, part } => {
            let day_input = read_lines("public/input_1");
            match part {
                Parts::One => println!("Day 1 Part 1: {}", day_1::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 1 Part 1: {}", day_1::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 2, part } => {
            let day_input = read_lines("public/input_2");
            match part {
                Parts::One => println!("Day 2 Part 1: {}", day_2::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 2 Part 1: {}", day_2::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 3, part } => {
            let day_input = read_lines("public/input_3");
            match part {
                Parts::One => println!("Day 3 Part 1: {}", day_3::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 3 Part 1: {}", day_3::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 4, part } => {
            let day_input = read_lines("public/input_4");
            match part {
                Parts::One => println!("Day 4 Part 1: {}", day_4::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 4 Part 1: {}", day_4::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 5, part } => {
            let day_input = read_lines("public/input_5");
            match part {
                Parts::One => println!("Day 5 Part 1: {}", day_5::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 5 Part 2: {}", day_5::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 6, part } => {
            let day_input = read_lines("public/input_6");
            match part {
                Parts::One => println!("Day 6 Part 1: {}", day_6::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 6 Part 2: {}", day_6::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 7, part } => {
            let day_input = read_lines("public/input_7");
            match part {
                Parts::One => println!("Day 7 Part 1: {}", day_7::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 7 Part 2: {}", day_7::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day: 8, part } => {
            let day_input = read_lines("public/input_8");
            match part {
                Parts::One => println!("Day 8 Part 1: {}", day_8::part_1(day_input).unwrap()),
                Parts::Two => println!("Day 8 Part 2: {}", day_8::part_2(day_input).unwrap()),
            }
        }
        DayCommand::Day { day, .. } => {
            eprintln!("Day {day} is not implemented")
        }
    }
}
