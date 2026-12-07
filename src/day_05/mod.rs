mod button;
mod combination;

use crate::util::read_input;
use combination::ButtonCombination;

pub fn part_1() -> usize {
    let input = read_input("src/day_05/input.txt");

    let combination = ButtonCombination::from_string(&input);
    combination.possible_outcomes(3).iter().sum()
}

pub fn part_2() -> usize {
    let input = read_input("src/day_05/input.txt");

    let combination = ButtonCombination::from_string(&input);
    combination.all_possible_outcomes().iter().sum()
}
