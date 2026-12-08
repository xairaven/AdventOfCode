use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day08Error {
    #[error("Input must contain only 3 lines, but there are {0}")]
    InputLength(usize),

    #[error("This line of input is not corresponding to rule structure: \"{0}\"")]
    LineStructure(String),

    #[error("Failed to parse number. {0}")]
    ParseNumber(std::num::ParseIntError),

    #[error("Position {0} is outside of the seed")]
    SeedIndex(usize),
}
