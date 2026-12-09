mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod util;

use std::{fmt::Display, io::stdin, time::Instant};

fn execute_day<T: Display>(part1: impl FnOnce() -> T, part2: impl FnOnce() -> T) {
    let start = Instant::now();
    println!("part 1: {} ({}µs)", part1(), start.elapsed().as_micros());
    let start = Instant::now();
    println!("part 2: {} ({}µs)", part2(), start.elapsed().as_micros());
}

fn main() {
    println!("solve for day: ");
    let mut buffer = String::new();
    stdin().read_line(&mut buffer).unwrap();

    let day = buffer.trim().parse().expect("type a valid number");

    println!("day {day}");

    match day {
        1 => execute_day(day_01::part_1, day_01::part_2),
        2 => execute_day(day_02::part_1, day_02::part_2),
        3 => execute_day(day_03::part_1, day_03::part_2),
        4 => execute_day(day_04::part_1, day_04::part_2),
        5 => execute_day(day_05::part_1, day_05::part_2),
        6 => execute_day(day_06::part_1, day_06::part_2),
        7 => execute_day(day_07::part_1, day_07::part_2),
        _ => {
            println!("not yet solved");
        }
    }
}
