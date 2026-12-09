use super::Position2D;
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
enum Instruction<'a> {
    At(Position2D),
    DistanceFrom(&'a str, Position2D),
    Between(&'a str, &'a str),
}

fn parse_number(input: Option<&str>) -> isize {
    input.unwrap().parse().unwrap()
}

fn parse_coordinates(input: &str) -> Position2D {
    let mut components = input.split(',');
    (
        parse_number(components.next()),
        parse_number(components.next()),
    )
}

impl<'a> Instruction<'a> {
    fn from_string(input: &'a str) -> (&'a str, Self) {
        let mut components = input.split(' ');

        let name = components.next().unwrap();
        components.next();

        let instruction = match components.next().unwrap() {
            "at" => {
                let coordinates = parse_coordinates(components.next().unwrap());
                Instruction::At(coordinates)
            }
            "between" => {
                let first = components.next().unwrap();
                components.next();
                let last = components.next().unwrap();

                Instruction::Between(first, last)
            }
            coordinates => {
                let distance = parse_coordinates(coordinates);

                components.next();
                let name = components.next().unwrap();

                Instruction::DistanceFrom(name, distance)
            }
        };

        (name, instruction)
    }
}

// A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B

pub struct InstructionSet<'a> {
    instructions: HashMap<&'a str, Instruction<'a>>,
}

impl<'a> InstructionSet<'a> {
    pub fn from_string(input: &'a str) -> Self {
        let mut instructions = HashMap::new();

        input.lines().for_each(|line| {
            let (name, instruction) = Instruction::from_string(line);

            instructions.insert(name, instruction);
        });

        Self { instructions }
    }
}

impl<'a> InstructionSet<'a> {
    fn find_coordinate(&self, name: &str) -> Position2D {
        let instruction = self.instructions.get(name).unwrap();

        let result = match instruction {
            Instruction::At(position) => *position,
            Instruction::Between(a, b) => {
                let a = self.find_coordinate(a);
                let b = self.find_coordinate(b);

                ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
            }
            Instruction::DistanceFrom(name, distance) => {
                let coordinate = self.find_coordinate(name);
                (coordinate.0 + distance.0, coordinate.1 + distance.1)
            }
        };

        result
    }

    pub fn find(&self, name: &str) -> Position2D {
        self.find_coordinate(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_instruction() {
        assert_eq!(
            Instruction::from_string("G is +0,-0 from H"),
            ("G", Instruction::DistanceFrom("H", (0, 0)))
        );

        assert_eq!(
            Instruction::from_string("SHOVEL is between F and C"),
            ("SHOVEL", Instruction::Between("F", "C"))
        );

        assert_eq!(
            Instruction::from_string("F is at 9960,13817"),
            ("F", Instruction::At((9960, 13817)))
        );
    }

    #[test]
    fn finds_shovel() {
        let input = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B";
        let set = InstructionSet::from_string(input);

        assert_eq!(set.find("SHOVEL"), (10185, 13797));
    }
}
