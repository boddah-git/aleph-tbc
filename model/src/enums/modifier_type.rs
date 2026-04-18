use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ModifierType {
    Additive(f64),
    Multiplicative(f64),
    Nullify,
}
