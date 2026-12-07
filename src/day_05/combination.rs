use std::collections::HashSet;

use super::button::Button;

pub struct ButtonCombination {
    buttons: Vec<Button>,
}

impl ButtonCombination {
    pub fn from_string(input: &str) -> Self {
        let buttons = input.split(" ").map(Button::from_string).collect();

        Self { buttons }
    }
}

impl ButtonCombination {
    pub fn possible_outcomes(&self, presses: usize) -> HashSet<usize> {
        let mut outcomes: HashSet<usize> = HashSet::new();

        for i in 0..presses {
            if i == 0 {
                self.buttons.iter().for_each(|button| {
                    outcomes.insert(button.apply(0));
                });
                continue;
            }

            for value in outcomes.clone().iter() {
                for button in self.buttons.iter() {
                    outcomes.insert(button.apply(*value));
                }
            }
        }

        outcomes
    }

    pub fn all_possible_outcomes(&self) -> HashSet<usize> {
        let mut outcomes: HashSet<usize> = HashSet::new();

        loop {
            let current_length = outcomes.len();

            if outcomes.is_empty() {
                self.buttons.iter().for_each(|button| {
                    outcomes.insert(button.apply(0));
                });
                continue;
            }

            for value in outcomes.clone().iter() {
                for button in self.buttons.iter() {
                    outcomes.insert(button.apply(*value));
                }
            }

            let new_length = outcomes.len();
            if new_length == current_length {
                break;
            }
        }

        outcomes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_possible_outcomes() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let combination = ButtonCombination::from_string(input);
        let result = combination.possible_outcomes(3);
        assert_eq!(result.iter().sum::<usize>(), 4268)
    }

    #[test]
    fn calculates_all_possible_outcomes() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let combination = ButtonCombination::from_string(input);
        let result = combination.all_possible_outcomes();
        assert_eq!(result.iter().sum::<usize>(), 35332647)
    }
}
