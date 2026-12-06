use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day06Error {
    #[error("There's no dash in input line \"{0}\"")]
    NoDashInLine(String),

    #[error("Failed to parse a number. {0}")]
    ParseNumber(#[from] std::num::ParseIntError),

    #[error("For unknown reasons, there are not 4 corners, but {0}")]
    NotFourCorners(usize),

    #[error("Did not found right rotation.")]
    DidNotFoundRotation,

    #[error("Index is out of bounds: [{0}, {1}]")]
    IndexOutOfBounds(usize, usize),

    #[error("Failed to get element of edge, bad index: {0}")]
    IndexOfEdgeElement(usize),

    #[error("Did not found result in rotated array map.")]
    DidNotFoundResult,
}
