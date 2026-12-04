use crate::ProjectError;
use crate::days::day04::errors::Day04Error;
use std::collections::HashSet;

// Answer: 8073

pub fn process(input: &str) -> Result<String, ProjectError> {
    let codes = parse_input(input)?;
    let mut sum: usize = 0;

    for code in codes {
        sum += process_code(&code);
    }

    Ok(sum.to_string())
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

fn parse_input(input: &str) -> Result<Vec<Vec<Color>>, Day04Error> {
    let mut codes = Vec::new();

    for line in input.lines() {
        let mut code = Vec::with_capacity(line.len());

        for symbol in line.chars() {
            let color = Color::try_from(symbol)?;
            code.push(color);
        }

        codes.push(code);
    }

    Ok(codes)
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
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        let actual = process(input).unwrap();
        let expected = "16".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = "rgbrgbrgbr";

        let actual = process(input).unwrap();
        let expected = "3".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_03() {
        let input = "?rv";

        let actual = process(input).unwrap();
        let expected = "2".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_04() {
        let input = "o??v???y";

        let actual = process(input).unwrap();
        let expected = "5".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_05() {
        let input = "??bg?v??";

        let actual = process(input).unwrap();
        let expected = "4".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_06() {
        let input = "??b?????";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_07() {
        let input = "???";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }
}
