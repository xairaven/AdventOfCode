use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day01Error {
    #[error("Failed to parse number: {0}")]
    InputToNumber(ParseIntError),
}
