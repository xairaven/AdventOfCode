use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day11Error {
    #[error(
        "Failed to get element of line by index, something wrong with line structure"
    )]
    LineStructure,

    #[error("Failed to parse a number. {0}")]
    ParseNumberError(#[from] std::num::ParseIntError),
}
