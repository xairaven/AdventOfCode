use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day02Error {
    #[error("There's not state by letter {0}")]
    UnknownLetter(char),
}
