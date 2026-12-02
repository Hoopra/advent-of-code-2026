mod robot;

use crate::util::read_input;
use robot::Robot;

pub fn part_1() -> usize {
    let input = read_input("src/day_02/input.txt");

    let robot = Robot::new(&input);

    robot.follow_sequence()
}

pub fn part_2() -> usize {
    let input = read_input("src/day_02/input.txt");

    let robot = Robot::new(&input);

    robot.follow_optimised_sequence()
}
