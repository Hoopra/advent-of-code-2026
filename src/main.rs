mod day_01;
mod util;

use std::{fmt::Display, io::stdin, time::Instant};

fn execute_day<T: Display>(part1: impl FnOnce() -> T, part2: impl FnOnce() -> T) {
    let start = Instant::now();
    println!("part 1: {} ({}µs)", part1(), start.elapsed().as_micros());
    println!("part 2: {} ({}µs)", part2(), start.elapsed().as_micros());
}

fn main() {
    println!("solve for day: ");
    let mut buffer = String::new();
    stdin().read_line(&mut buffer).unwrap();

    let day = buffer.trim().parse().expect("type a valid number");

    println!("day {day}");

    match day {
        1 => execute_day(day_01::solve_part_1, day_01::solve_part_2),
        _ => {
            println!("not yet solved");
        }
    }
}
