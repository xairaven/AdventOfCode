use thiserror::Error;

#[derive(Debug, Error)]
pub enum Day07Error {
    #[error("Failed to parse line structure. Line: \"{0}\"")]
    LineStructure(String),

    #[error("Failed to parse coordinates. Input: \"{0}\"")]
    Coordinates(String),

    #[error("Failed to parse coordinate number. {0}")]
    CoordinateNumber(std::num::ParseIntError),

    #[error("Failed to parse coordinate delta. Input: \"{0}\"")]
    Delta(String),

    #[error("Failed to parse delta number. {0}")]
    DeltaNumber(std::num::ParseIntError),

    #[error("Instruction for ID \"{0}\" is not found")]
    InstructionNotFound(String),

    #[error("Failed to parse isize as usize without overflow. {0}")]
    CastUsize(std::num::TryFromIntError),

    #[error("Failed to find result")]
    ResultNotFound,

    #[error("Location instructions contradict each other")]
    InconsistentSystem,

    #[error("Result coordinates are not integers")]
    NotInteger,
}
