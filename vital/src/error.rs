use core::ids::{CombatantId, VitalId};
use std::{error::Error, fmt::Display};

#[derive(Debug)]
pub enum VitalError {
    VitalNotFound(VitalId),
    CombatantNotFound(CombatantId),
    ExceededMaxCapacity,
}

impl Display for VitalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VitalError::VitalNotFound(id) => write!(f, "Vital with ID {} not found", id),
            VitalError::ExceededMaxCapacity => write!(f, "Value exceeded the Vital's capacity"),
            VitalError::CombatantNotFound(id) => write!(f, "Combatant with ID {:?} not found", id),
        }
    }
}

impl Error for VitalError {}
