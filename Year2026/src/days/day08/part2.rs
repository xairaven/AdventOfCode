use crate::ProjectError;
use crate::days::day08::errors::Day08Error;

// Answer: cwjppcvhfcwjhqhf

pub fn process(input: &str) -> Result<String, ProjectError> {
    let data = InputData::try_from(input)?;
    let password = get_password(&data)?;

    Ok(password)
}

type Error = Day08Error;
type Number = usize;

fn get_password(data: &InputData) -> Result<String, Error> {
    let seed: Vec<char> = data.seed.chars().collect();

    (data.start..data.start + data.length)
        .map(|position| letter_at(&seed, position))
        .collect()
}

fn letter_at(seed: &[char], mut position: Number) -> Result<char, Error> {
    while position > seed.len() {
        let step = find_step(seed.len(), position);
        let offset = position - length_after(seed.len(), step - 1);
        position = 2 * step - offset;
    }

    position
        .checked_sub(1)
        .and_then(|index| seed.get(index))
        .copied()
        .ok_or(Error::SeedIndex(position))
}

const fn find_step(seed_length: Number, position: Number) -> Number {
    let mut low: Number = 1;
    let mut high: Number = 1;
    while length_after(seed_length, high) < position {
        high *= 2;
    }

    while low < high {
        let middle = low + (high - low) / 2;
        if length_after(seed_length, middle) < position {
            low = middle + 1;
        } else {
            high = middle;
        }
    }

    low
}

const fn length_after(seed_length: Number, step: Number) -> Number {
    seed_length + step * (step + 1) / 2
}

#[derive(Debug, PartialEq, Clone)]
struct InputData {
    pub seed: String,
    pub start: Number,
    pub length: Number,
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
        let start: Number = start.parse().map_err(Error::ParseNumber)?;
        let start = start + 100_000_000_000_000;
        let length: Number = length.parse().map_err(Error::ParseNumber)?;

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
            start: 100000000000060,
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
        let expected = "edebcaac".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_part_1_positions() {
        let data = InputData {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };

        let actual = get_password(&data).unwrap();
        let expected = "dceacbed".to_string();

        assert_eq!(actual, expected);
    }
}
