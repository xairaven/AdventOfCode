use crate::ProjectError;

// Answer: 3895

#[allow(
    clippy::unnecessary_wraps,
    reason = "This function is the same for all days, so Result have to be used"
)]
pub fn process(input: &str) -> Result<String, ProjectError> {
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

    Ok(distance.to_string())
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "obbvb";

        let actual = process(input).unwrap();
        let expected = "16".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = "roygbv";

        let actual = process(input).unwrap();
        let expected = "11".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_03() {
        let input = "vbgyor";

        let actual = process(input).unwrap();
        let expected = "30".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_04() {
        let input = "vvvvvv";

        let actual = process(input).unwrap();
        let expected = "35".to_string();

        assert_eq!(actual, expected);
    }
}
