use crate::ProjectError;
use crate::days::day02::errors::Day02Error;

// Answer: 6337

#[allow(
    clippy::unnecessary_wraps,
    reason = "This function is the same for all days, so Result have to be used"
)]
pub fn process(input: &str) -> Result<String, ProjectError> {
    let chars: Vec<char> = input.chars().collect();
    let mut states: Vec<State> = chars
        .iter()
        .map(|&c| State::by_letter(c))
        .collect::<Result<_, _>>()?;
    states.sort_by_key(State::weight);
    states.reverse();

    let input: String = states.iter().map(State::letter).collect();

    let distance = calculate_distance_by_path(&input);
    Ok(distance.to_string())
}

fn calculate_distance_by_path(input: &str) -> usize {
    let mut current_state = State::default();
    let mut distance: usize = 0;
    let mut counter: usize;

    for command in input.chars() {
        current_state = current_state.next_state();
        counter = 1;
        loop {
            if current_state.letter() == command {
                distance += counter;
                break;
            }

            current_state = current_state.next_state();
            counter += 1;
        }
    }

    distance
}

#[derive(Debug, Default)]
enum State {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl State {
    pub const fn letter(&self) -> char {
        match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
        }
    }

    pub const fn by_letter(letter: char) -> Result<Self, Day02Error> {
        match letter {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(Day02Error::UnknownLetter(letter)),
        }
    }

    pub const fn next_state(&self) -> Self {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }

    pub const fn weight(&self) -> u8 {
        match self {
            Self::Red => 6,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "rybryb";

        let actual = process(input).unwrap();
        let expected = "32".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = "vrvbvg";

        let actual = process(input).unwrap();
        let expected = "33".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_03() {
        let input = "groovyyoyo";

        let actual = process(input).unwrap();
        let expected = "55".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_04() {
        let input = "roygbvroygbvroygbv";

        let actual = process(input).unwrap();
        let expected = "103".to_string();

        assert_eq!(actual, expected);
    }
}
