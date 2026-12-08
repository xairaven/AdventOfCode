use crate::ProjectError;
use crate::days::day08::errors::Day08Error;
use std::ops::Add;

// Answer: hfcwjvcpqhvwjpqh

pub fn process(input: &str) -> Result<String, ProjectError> {
    let data = InputData::try_from(input)?;
    let full_password = mutate_until_length(data.seed, data.start + data.length, 0, 1)?;
    let password = password_from_total(&full_password, data.start, data.length);

    Ok(password)
}

type Error = Day08Error;

fn mutate_until_length(
    input: String, total_length: usize, current: usize, current_length: usize,
) -> Result<String, Error> {
    if input.len() >= total_length {
        return Ok(input);
    }

    let piece = input
        .chars()
        .skip(current)
        .take(current_length)
        .collect::<String>();
    let piece = piece.chars().rev().collect::<String>();
    let new = input.add(piece.as_str());

    let current = current + 1;
    let current_length = current_length + 1;

    mutate_until_length(new, total_length, current, current_length)
}

fn password_from_total(full: &str, start: usize, length: usize) -> String {
    full.chars()
        .skip(start - 1)
        .take(length)
        .collect::<String>()
}

#[derive(Debug, PartialEq, Clone)]
struct InputData {
    pub seed: String,
    pub start: usize,
    pub length: usize,
}

impl TryFrom<&str> for InputData {
    type Error = Day08Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let lines: Vec<&str> = value.lines().collect();
        if lines.len() != 3 {
            return Err(Error::InputLength(lines.len()));
        }

        let seed_line = lines.first().ok_or(Error::InputLength(lines.len()))?;
        let start_line = lines.get(1).ok_or(Error::InputLength(lines.len()))?;
        let length_line = lines.get(2).ok_or(Error::InputLength(lines.len()))?;

        let seed = seed_line
            .split_ascii_whitespace()
            .last()
            .ok_or_else(|| Error::LineStructure(seed_line.to_string()))?;
        let start = start_line
            .split_ascii_whitespace()
            .last()
            .ok_or_else(|| Error::LineStructure(start_line.to_string()))?;
        let length = length_line
            .split_ascii_whitespace()
            .last()
            .ok_or_else(|| Error::LineStructure(length_line.to_string()))?;

        let seed = seed.to_string();
        let start: usize = start.parse().map_err(Error::ParseNumber)?;
        let length: usize = length.parse().map_err(Error::ParseNumber)?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        let actual = InputData::try_from(input).unwrap();
        let expected = InputData {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        let actual = process(input).unwrap();
        let expected = "dceacbed".to_string();

        assert_eq!(actual, expected);
    }
}
