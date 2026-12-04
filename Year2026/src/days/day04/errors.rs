use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day04Error {
    #[error("Unknown color: {0}")]
    UnknownColor(char),
}
