use aleph_core::ids::{CombatantId, StatId, VitalId};
use event::model::EventId;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ArenaError {
    #[error("Combatant with ID {0:?} is not in this arena")]
    UnknownCombatant(CombatantId),
    #[error("Vital with ID {0} was never registered")]
    UnknownVital(VitalId),
    #[error("Stat with ID {0} was never registered")]
    UnknownStat(StatId),
    #[error("This arena has no turn order")]
    NoTurnOrder,
    #[error("The event is not an effect trigger")]
    NotATrigger,
    #[error("Event {0} is not an open action")]
    NotOpen(EventId),
    #[error(transparent)]
    Vital(#[from] vital::error::VitalError),
    #[error(transparent)]
    Stat(#[from] stat::error::StatError),
    #[error(transparent)]
    Effect(#[from] effect::error::effect::EffectError),
    #[error(transparent)]
    Registry(#[from] effect::error::registry::EffectRegistryError),
    #[error(transparent)]
    Turn(#[from] turn::error::TurnError),
    #[error(transparent)]
    Event(#[from] event::error::EventError),
}

pub type ArenaResult<T> = Result<T, ArenaError>;
