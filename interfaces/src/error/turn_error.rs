use std::{error::Error, fmt::Display};

#[derive(Debug)]
pub enum TurnError {
    TurnAlreadyStarted,
    TurnAlreadyEnded,
}

impl Display for TurnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TurnError::TurnAlreadyStarted => write!(f, "Turn has already started"),
            TurnError::TurnAlreadyEnded => write!(f, "Turn has already ended"),
        }
    }
}

impl Error for TurnError {}
pub type TurnResult<T> = Result<T, TurnError>;
