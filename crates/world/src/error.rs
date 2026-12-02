use thiserror::Error;

#[derive(Error, Debug)]
pub enum MapError {
    #[error("Map file is corrupted")]
    MapFileCorrupted(#[from] std::io::Error),
    #[error("Map file is empty: {}", file_path)]
    FileEmpty { file_path: String },
    #[error(
        "Spawn position can't be more than 1 spawn position. You have spawn position at {}, {}",
        position_x,
        position_y
    )]
    SeveralSpawnPosition {
        position_x: usize,
        position_y: usize,
    },
    #[error("Unknown char in map")]
    UnknownCharInMap(String),
    #[error("None spawn position")]
    NoneSpawnPosition,
    #[error("Line width expected: {}, but got {}", expected, actual)]
    LineWidthError { expected: usize, actual: usize },
}
