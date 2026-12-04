use crate::ProjectError;
use crate::days::day04::errors::Day04Error;
use std::collections::HashSet;

// Answer: 1861

pub fn process(input: &str) -> Result<String, ProjectError> {
    let code = parse_input(input)?;
    let instructions = process_code(&code);
    Ok(instructions.to_string())
}

fn process_code(code: &[Color]) -> usize {
    let maximum = code.len();

    'length_check: for length in 1..code.len() {
        let chunks: Vec<&[Color]> = code.chunks(length).collect();

        // Checking all symbols in subcode
        for i in 0..length {
            let mut colors_by_index_in_chunk = Vec::new();

            for chunk in &chunks {
                let Some(element) = chunk.get(i) else {
                    continue;
                };

                colors_by_index_in_chunk.push(element);
            }

            let mut set: HashSet<Color> = colors_by_index_in_chunk
                .into_iter()
                .map(ToOwned::to_owned)
                .collect();
            set.remove(&Color::Unknown);
            if set.len() > 1 {
                continue 'length_check;
            }
        }

        return length;
    }

    maximum
}

fn parse_input(input: &str) -> Result<Vec<Color>, Day04Error> {
    let line = input.replace('\n', "");

    let mut code = Vec::with_capacity(line.len());

    for symbol in line.chars() {
        let color = Color::try_from(symbol)?;
        code.push(color);
    }

    Ok(code)
}

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,

    Unknown,
}

impl TryFrom<char> for Color {
    type Error = Day04Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Unknown),
            _ => Err(Self::Error::UnknownColor(value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        let actual = process(input).unwrap();
        let expected = "16".to_string();

        assert_eq!(actual, expected);
    }
}
