use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day05Error {
    #[error("Failed to parse input number. {0}")]
    ParseNumber(#[from] ParseIntError),

    #[error("Failed to parse replace command. {0}")]
    WrongReplace(String),

    #[error("Failed to pop value from the BFS queue")]
    FailedPopQueue,
}
