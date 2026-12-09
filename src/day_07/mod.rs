mod instruction;
mod position;

use crate::util::read_input;
use instruction::InstructionSet;
use position::Position2D;

pub fn part_1() -> String {
    let input = read_input("src/day_07/input.txt");

    let set = InstructionSet::from_string(&input);
    let position = set.find("SHOVEL");

    format!("{},{}", position.0, position.1)
}

pub fn part_2() -> String {
    let _input = read_input("src/day_07/input.txt");

    "".to_string()
}
