use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day10Error {
    #[error("Unknown type of cell: {0}")]
    UnknownSymbol(char),

    #[error("For some reason, vertex not found. Unreachable.")]
    VertexNotFound,

    #[error("For some reason, path in graph not found.")]
    PathNotFound,
}
