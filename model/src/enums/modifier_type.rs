use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ModifierType {
    Additive(f64),
    Multiplicative(f64),
    Nullify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModifierCategory {
    Buff,
    Debuff,
    Equipment,
    Passive,
    Consumable,
}
