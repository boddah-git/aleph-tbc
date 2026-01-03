use serde::{Deserialize, Serialize};

use crate::enums::event_type::EventType;

pub type EffectId = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: EffectId,
    pub triggers: Vec<EventType>,
    pub turns_left: Option<u8>,
}
