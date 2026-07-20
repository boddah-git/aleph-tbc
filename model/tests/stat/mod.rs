use model::stat::modifier::{ModifierDefinition, ModifierType};

pub(crate) fn buff_mod(value: f64) -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Additive(value)).build()
}

pub(crate) fn mul_mod(value: f64) -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Multiplicative(value)).build()
}

pub(crate) fn nullify_mod() -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Nullify).build()
}

mod addition_tests;
mod clamping_tests;
mod constructor_tests;
mod multiplication_tests;
mod nullification_tests;
mod stacking_tests;
