use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day09Error {
    #[error("Unexpected character '{0}'")]
    UnexpectedCharacter(char),
}
