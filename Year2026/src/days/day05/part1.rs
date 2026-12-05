use crate::ProjectError;
use crate::days::day05::errors::Day05Error;
use itertools::Itertools;
use std::collections::HashSet;

// Answer: 17661

pub fn process(input: &str) -> Result<String, ProjectError> {
    let buttons = parse_buttons(input)?;

    let mut all_combinations: Vec<Vec<Button>> =
        buttons.iter().map(|b| vec![*b]).collect();

    let mut combinations = std::iter::repeat_n(buttons.iter(), 3)
        .multi_cartesian_product()
        .map(|inner| inner.into_iter().copied().collect())
        .collect();
    all_combinations.append(&mut combinations);
    let mut combinations = std::iter::repeat_n(buttons.iter(), 2)
        .multi_cartesian_product()
        .map(|inner| inner.into_iter().copied().collect())
        .collect();
    all_combinations.append(&mut combinations);

    let mut results: HashSet<usize> = HashSet::new();
    for combination in all_combinations {
        let value = compute_with_combination(&combination)?;
        results.insert(value);
    }

    let sum: usize = results.iter().sum();

    Ok(sum.to_string())
}

fn compute_with_combination(buttons: &[Button]) -> Result<usize, Day05Error> {
    let mut value: usize = 0;

    for button in buttons {
        value = button.compute(value)?;
    }

    Ok(value)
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

        match self {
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
        }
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
        let expected = "4268".to_string();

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
    fn example_02() {
        let input = "";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "0".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_03() {
        let input = "[9][oct][bksp]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_04() {
        let input = "[9][/2][/2]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "2".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_05() {
        let input = "[9][/2]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "4".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_06() {
        let input = "[9][oct][/2]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "5".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_07() {
        let input = "[9][*9][bksp]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "8".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_08() {
        let input = "[9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "9".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_09() {
        let input = "[9][oct]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "11".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_10() {
        let input = "[9][oct][oct]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "13".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_11() {
        let input = "[9][/2][*9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "36".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_12() {
        let input = "[9][*9][/2]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "40".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_13() {
        let input = "[9][9][/2]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "49".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_14() {
        let input = "[9][*9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "81".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_15() {
        let input = "[9][*9][1->9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "89".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_16() {
        let input = "[9][9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "99".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_17() {
        let input = "[9][oct][9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "119".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_18() {
        let input = "[9][*9][oct]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "121".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_19() {
        let input = "[9][9][oct]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "143".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_20() {
        let input = "[9][*9][*9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "729".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_21() {
        let input = "[9][*9][9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "819".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_22() {
        let input = "[9][9][*9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "891".to_string();

        assert_eq!(actual.to_string(), expected);
    }

    #[test]
    fn example_23() {
        let input = "[9][9][9]";
        let buttons = parse_buttons(input).unwrap();

        let actual = compute_with_combination(&buttons).unwrap();
        let expected = "999".to_string();

        assert_eq!(actual.to_string(), expected);
    }
}
