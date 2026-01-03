use serde::{Deserialize, Serialize};

use crate::stat::Stat;

/// Character attributes that affect combat performance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttributeType {
    Vitality = 0,
    Mind,
    Agility,
    Luck,
    Endurance,
    Power,
    Hex,
}

pub const ATTRIBUTE_TYPE_COUNT: usize = 7;
pub type Attributes = [Stat; ATTRIBUTE_TYPE_COUNT];
