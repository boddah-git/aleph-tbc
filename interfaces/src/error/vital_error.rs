use std::{error::Error, fmt::Display};

use model::vitals::VitalId;

#[derive(Debug)]
pub enum VitalError {
    VitalNotFound(VitalId),
    ExceededMaxCapacity,
}

impl Display for VitalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VitalError::VitalNotFound(id) => write!(f, "Vital with ID {} not found", id),
            VitalError::ExceededMaxCapacity => write!(f, "Value exceeded the Vital's capacity"),
        }
    }
}

impl Error for VitalError {}
pub type VitalResult<T> = Result<T, VitalError>;