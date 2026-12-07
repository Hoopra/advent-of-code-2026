#[derive(Debug, PartialEq, Eq)]
pub enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    pub fn from_string(input: &str) -> Self {
        let command = &input[1..input.len() - 1];

        if command.contains('*') {
            let number = command[1..].parse().unwrap();
            return Button::Multiply(number);
        }

        if command.contains('/') {
            let number = command[1..].parse().unwrap();
            return Button::Divide(number);
        }

        if command.contains("->") {
            let mut parts = command.split("->");
            let start = parts.next().unwrap().parse().unwrap();
            let end = parts.next().unwrap().parse().unwrap();
            return Button::Replace(start, end);
        }

        if command == "oct" {
            return Button::Octal;
        }

        if command == "bksp" {
            return Button::Backspace;
        }

        let number = command.parse().unwrap();
        Button::Append(number)
    }
}

impl Button {
    pub fn apply(&self, input: usize) -> usize {
        let result = match self {
            Button::Append(value) => {
                if input == 0 {
                    return *value;
                }

                let mut result = input.to_string();
                result.push_str(&value.to_string());
                result
            }
            Button::Multiply(value) => (input * value).to_string(),
            Button::Divide(value) => (input / value).to_string(),
            Button::Replace(a, b) => input.to_string().replace(&format!("{a}"), &format!("{b}")),
            Button::Backspace => {
                if input == 0 {
                    return input;
                }

                let mut result = input.to_string();
                result.pop();
                match result.len() {
                    0 => String::from("0"),
                    _ => result,
                }
            }
            Button::Octal => {
                if input == 0 {
                    return 0;
                }

                let mut number = input;
                let mut octal = String::new();

                while number > 0 {
                    let remainder = number % 8;
                    octal.push_str(&remainder.to_string());
                    number /= 8;
                }

                let result: String = octal.chars().rev().collect();
                result
            }
        };

        match result.len() > 4 {
            true => input,
            false => result.parse().unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_button_from_string() {
        assert_eq!(Button::from_string("[12]"), Button::Append(12));
        assert_eq!(Button::from_string("[*5]"), Button::Multiply(5));
        assert_eq!(Button::from_string("[/5]"), Button::Divide(5));
        assert_eq!(Button::from_string("[2->3]"), Button::Replace(2, 3));
        assert_eq!(Button::from_string("[oct]"), Button::Octal);
        assert_eq!(Button::from_string("[bksp]"), Button::Backspace);
    }

    #[test]
    fn applies_button_operation() {
        let button = Button::Append(12);
        assert_eq!(button.apply(0), 12);
        assert_eq!(button.apply(5), 512);

        let button = Button::Multiply(5);
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(5), 25);

        let button = Button::Divide(7);
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(16), 2);

        let button = Button::Backspace;
        assert_eq!(button.apply(1211), 121);
        assert_eq!(button.apply(0), 0);

        let button = Button::Octal;
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(123), 173);

        let button = Button::Replace(11, 12);
        assert_eq!(button.apply(1211), 1212);
        assert_eq!(button.apply(1314), 1314);
    }
}
