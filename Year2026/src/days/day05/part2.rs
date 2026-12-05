use crate::ProjectError;
use crate::days::day05::errors::Day05Error;
use std::collections::{HashSet, VecDeque};

// Answer: 42533537

pub fn process(input: &str) -> Result<String, ProjectError> {
    let buttons = parse_buttons(input)?;
    let sum = search_sum(&buttons)?;

    Ok(sum.to_string())
}

fn search_sum(buttons: &[Button]) -> Result<usize, Day05Error> {
    type Error = Day05Error;

    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut saw: HashSet<usize> = HashSet::new();

    queue.push_back(0);

    while !queue.is_empty() {
        let current = queue.pop_front().ok_or(Error::FailedPopQueue)?;

        for button in buttons {
            let result = button.compute(current)?;

            if saw.contains(&result) || queue.contains(&result) {
                continue;
            }

            queue.push_back(result);
        }

        saw.insert(current);
    }

    Ok(saw.iter().sum())
}

fn parse_buttons(input: &str) -> Result<Vec<Button>, Day05Error> {
    let contents: Vec<&str> = input
        .split('[')
        .filter_map(|part| part.split_once(']').map(|(inside, _)| inside))
        .collect();

    let mut buttons = Vec::with_capacity(contents.len());

    for content in contents {
        let button = Button::try_from(content)?;
        buttons.push(button);
    }

    Ok(buttons)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace { what: usize, to: usize },
    Octal,
    RemoveRightmost,
}

impl Button {
    fn compute(&self, input: usize) -> Result<usize, Day05Error> {
        type Error = Day05Error;

        let value = match self {
            Self::Append(number) => {
                let result = if input == 0 {
                    *number
                } else {
                    input * 10 + *number
                };
                Ok(result)
            },
            Self::Multiply(number) => Ok(*number * input),
            Self::Divide(number) => Ok(input / number),
            Self::Replace { what, to } => input
                .to_string()
                .replace(&what.to_string(), &to.to_string())
                .parse()
                .map_err(Error::ParseNumber),
            Self::Octal => format!("{input:o}").parse().map_err(Error::ParseNumber),
            Self::RemoveRightmost => {
                let mut input = input.to_string();
                input.pop();

                if input.is_empty() {
                    return Ok(0);
                }

                input.parse().map_err(Error::ParseNumber)
            },
        }?;

        Ok(if value < 10000 { value } else { input })
    }
}

// Based on contents between "[]"
impl TryFrom<&str> for Button {
    type Error = Day05Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        let input = input.trim();

        let button = if input.starts_with('*') {
            // Multiply
            let number = input.replace('*', "");
            let number: usize = number.parse().map_err(Self::Error::ParseNumber)?;
            Self::Multiply(number)
        } else if input.starts_with('/') {
            // Division
            let number = input.replace('/', "");
            let number: usize = number.parse().map_err(Self::Error::ParseNumber)?;
            Self::Divide(number)
        } else if input.contains("->") {
            // Replace
            let numbers = input
                .split_once("->")
                .ok_or_else(|| Self::Error::WrongReplace(input.to_string()))?;

            let what: usize = numbers.0.parse().map_err(Self::Error::ParseNumber)?;
            let to: usize = numbers.1.parse().map_err(Self::Error::ParseNumber)?;

            Self::Replace { what, to }
        } else if input.eq("oct") {
            Self::Octal
        } else if input.eq("bksp") {
            Self::RemoveRightmost
        } else {
            // Append
            let number: usize = input.parse().map_err(Self::Error::ParseNumber)?;
            Self::Append(number)
        };

        Ok(button)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let actual = process(input).unwrap();
        let expected = "35332647".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_01_buttons() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let actual = parse_buttons(input).unwrap();
        let expected = vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace { what: 1, to: 9 },
            Button::Octal,
            Button::RemoveRightmost,
        ];

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_overflow() {
        let input_buttons = "[*2] [*2] [/2]";
        let input_number: usize = 4096;

        let buttons = parse_buttons(input_buttons).unwrap();
        let mut actual: usize = input_number;
        for button in buttons {
            actual = button.compute(actual).unwrap();
        }

        let expected = input_number;

        assert_eq!(actual, expected);
    }
}
