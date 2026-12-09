mod grid;

use crate::util::read_input;
use grid::Grid;

pub fn part_1() -> usize {
    let input = read_input("src/day_06/input.txt");

    Grid::from_string(&input).find_center()
}

pub fn part_2() -> usize {
    let _input = read_input("src/day_06/input.txt");

    0
}
