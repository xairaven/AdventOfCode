use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day03Error {
    #[error("Input must have only '.' and '#', so {0} is unknown type of object")]
    UnknownSymbol(char),

    #[error("Row with index of {0} is not found")]
    BadRow(usize),

    #[error("Column with index of {0} is not found")]
    BadColumn(usize),
}
