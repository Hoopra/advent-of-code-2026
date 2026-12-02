use std::collections::HashMap;

const SEQUENCE_LENGTH: usize = 6;

#[repr(usize)]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Hash)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn value(&self) -> usize {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    fn from_value(value: usize) -> Self {
        match value {
            0 => Color::Red,
            1 => Color::Orange,
            2 => Color::Yellow,
            3 => Color::Green,
            4 => Color::Blue,
            _ => Color::Violet,
        }
    }
}

fn color_from_character(character: char) -> Color {
    match character {
        'r' => Color::Red,
        'o' => Color::Orange,
        'y' => Color::Yellow,
        'g' => Color::Green,
        'b' => Color::Blue,
        _ => Color::Violet,
    }
}

fn sequence_from_string(input: &str) -> Vec<Color> {
    input.chars().map(color_from_character).collect()
}

pub struct Robot {
    waypoint: Color,
    sequence: Vec<Color>,
}

impl Robot {
    pub fn new(sequence_input: &str) -> Self {
        Self {
            sequence: sequence_from_string(sequence_input),
            waypoint: Color::Red,
        }
    }
}

fn distance_between_waypoints(a: &Color, b: &Color) -> usize {
    let a = a.value();
    let b = b.value();

    match b > a {
        true => SEQUENCE_LENGTH - b + a,
        false if b == a => SEQUENCE_LENGTH,
        _ => a - b,
    }
}

fn construct_map(waypoints: Vec<Color>) -> HashMap<Color, usize> {
    let mut map: HashMap<Color, usize> = HashMap::new();

    for waypoint in waypoints {
        let value = map.get(&waypoint).unwrap_or(&0);
        map.insert(waypoint, value + 1);
    }

    map
}

fn drain_best_waypoint(
    map: &mut HashMap<Color, usize>,
    waypoint: &Color,
) -> Option<(Color, usize)> {
    if map.is_empty() {
        return None;
    }

    let start = waypoint.value();

    for i in 0..SEQUENCE_LENGTH {
        let next_value = match start > i {
            _ if i == 0 => start,
            true => start - i,
            false => SEQUENCE_LENGTH - i,
        };

        let option = Color::from_value(next_value);
        let found = map.get(&option);

        if let Some(found) = found
            && found > &0
        {
            let distance = distance_between_waypoints(&option, waypoint);

            let remaining = found - 1;
            match remaining {
                0 => map.remove(&option),
                _ => map.insert(option.clone(), remaining),
            };

            return Some((option, distance));
        }
    }

    None
}

impl Robot {
    pub fn follow_sequence(mut self) -> usize {
        let mut total_steps = 0;

        for waypoint in self.sequence {
            let new_waypoint = waypoint.clone();

            total_steps += distance_between_waypoints(&waypoint, &self.waypoint);

            self.waypoint = new_waypoint;
        }

        total_steps
    }

    pub fn follow_optimised_sequence(mut self) -> usize {
        let mut waypoint_map = construct_map(self.sequence);

        let mut total_steps = 0;

        while let Some((next_waypoint, steps)) =
            drain_best_waypoint(&mut waypoint_map, &self.waypoint)
        {
            self.waypoint = next_waypoint;
            total_steps += steps;
        }

        total_steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robot_follows_waypoints() {
        let robot = Robot::new("roygbv");
        assert_eq!(robot.follow_sequence(), 11);

        let robot = Robot::new("vbgyor");
        assert_eq!(robot.follow_sequence(), 30);

        let robot = Robot::new("vvvvvv");
        assert_eq!(robot.follow_sequence(), 35);
    }

    #[test]
    fn robot_follows_optimised_route() {
        let robot = Robot::new("vrvbvg");
        assert_eq!(robot.follow_optimised_sequence(), 33);

        let robot = Robot::new("groovyyoyo");
        assert_eq!(robot.follow_optimised_sequence(), 55);

        let robot = Robot::new("roygbvroygbvroygbv");
        assert_eq!(robot.follow_optimised_sequence(), 103);
    }
}
