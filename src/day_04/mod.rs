mod barcode;

use crate::util::read_input;
use barcode::Barcode;

pub fn part_1() -> usize {
    let input = read_input("src/day_04/input.txt");

    input
        .lines()
        .map(|line| Barcode::from_string(line).minimum_repeating_sequence())
        .sum()
}

pub fn part_2() -> usize {
    let input = read_input("src/day_04/input.txt");

    Barcode::from_string(&input.replace("\n", "")).minimum_repeating_sequence()
}
