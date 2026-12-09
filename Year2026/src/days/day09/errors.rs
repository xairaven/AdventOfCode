use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day09Error {
    #[error("Unexpected character '{0}'")]
    UnexpectedCharacter(char),

    #[error("No valid single loop in input.")]
    NoValidSingleLoop,

    #[error("For some reason, index is out of bounds: {0}, {1}")]
    IndexOutOfBounds(usize, usize),
}
