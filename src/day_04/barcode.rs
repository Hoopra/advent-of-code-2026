use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl Color {
    fn from_character(character: char) -> Self {
        match character {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => Color::Unknown,
        }
    }
}

impl Color {
    fn is_equivalent(&self, other: &Color) -> bool {
        if self == &Color::Unknown || other == &Color::Unknown {
            return true;
        }

        self == other
    }
}

pub struct Barcode {
    sequence: Vec<Color>,
}

fn is_repeating_sequence(sequence: &Vec<&Color>, full_sequence: &Vec<Color>) -> bool {
    if sequence.len() >= full_sequence.len() {
        return true;
    }

    let mut defined_sequence: HashMap<usize, &Color> = HashMap::new();

    for (i, target_color) in full_sequence.iter().enumerate() {
        let sequence_index = i % sequence.len();
        let sequence_color = sequence.get(sequence_index).unwrap();

        match sequence_color {
            Color::Unknown if target_color != &Color::Unknown => {
                defined_sequence.insert(sequence_index, target_color);
            }
            color if !defined_sequence.contains_key(&sequence_index) => {
                defined_sequence.insert(sequence_index, color);
            }
            _ => {}
        };
    }

    for (i, value) in full_sequence.iter().enumerate() {
        let sequence_index = i % defined_sequence.len();
        let other = defined_sequence.get(&sequence_index).unwrap();

        if !value.is_equivalent(other) {
            return false;
        }
    }

    true
}

fn sequence_from_string(input: &str) -> Vec<Color> {
    input
        .chars()
        .map(|character| Color::from_character(character))
        .collect()
}

impl Barcode {
    pub fn from_string(input: &str) -> Self {
        let sequence = sequence_from_string(input);

        Self { sequence }
    }
}

impl Barcode {
    pub fn minimum_repeating_sequence(&self) -> usize {
        let mut sequence = self.sequence.iter();

        let mut current_sequence: Vec<&Color> = vec![];

        while let Some(color) = sequence.next() {
            current_sequence.push(color);

            if is_repeating_sequence(&current_sequence, &self.sequence) {
                return current_sequence.len();
            }
        }

        self.sequence.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_true_if_pattern_repeats() {
        let sequence = sequence_from_string("??b?????");
        let expected = sequence_from_string("b");
        assert_eq!(
            is_repeating_sequence(&expected.iter().collect(), &sequence),
            true
        );

        let sequence = sequence_from_string("o??v???y");
        let expected = sequence_from_string("ovyvo");
        assert_eq!(
            is_repeating_sequence(&expected.iter().collect(), &sequence),
            true
        );

        let sequence = sequence_from_string("o??v???y");
        let expected = sequence_from_string("o?");
        assert_eq!(
            is_repeating_sequence(&expected.iter().collect(), &sequence),
            false
        );
    }

    #[test]
    fn finds_shortest_repeating_sequence() {
        let input = "?rv";
        let barcode = Barcode::from_string(input);
        assert_eq!(barcode.minimum_repeating_sequence(), 2);

        let input = "??b?????";
        let barcode = Barcode::from_string(input);
        assert_eq!(barcode.minimum_repeating_sequence(), 1);

        let input = "o??v???y";
        let barcode = Barcode::from_string(input);
        assert_eq!(barcode.minimum_repeating_sequence(), 5);
    }
}
