use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day12Error {
    #[error("Invalid room header format: {0}")]
    InvalidHeader(String),

    #[error("Missing recursive or mundane grid for room '{0}'")]
    MissingGrid(char),

    #[error("Grid dimensions must be non-empty and uniform squares")]
    InvalidGridDimensions,

    #[error("Unknown cell symbol '{0}' in mundane grid")]
    UnknownCellSymbol(char),

    #[error("Expected exactly one opening on each outer wall of room '{0}'")]
    InvalidWallOpenings(char),

    #[error("Referenced undefined room '{0}'")]
    UndefinedRoom(char),

    #[error("Root room 'T' not found")]
    MissingRootRoom,

    #[error("No path found from left edge to right edge")]
    PathNotFound,
}
