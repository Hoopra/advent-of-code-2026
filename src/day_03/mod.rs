mod grid;

use crate::util::read_input;
use grid::Grid;

pub fn part_1() -> usize {
    let input = read_input("src/day_03/input.txt");

    Grid::from_string(&input).count_squares()
}

pub fn part_2() -> usize {
    let input = read_input("src/day_03/input.txt");

    Grid::from_string(&input).count_rotated_squares()
}
