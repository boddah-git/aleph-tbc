use crate::{
    enums::modifier_type::{ModifierCategory, ModifierType},
    stat::modifier::Modifier,
};

pub(crate) fn buff_mod(value: f64) -> Modifier {
    Modifier::new(ModifierType::Additive(value), ModifierCategory::Buff)
}

pub(crate) fn mul_mod(value: f64) -> Modifier {
    Modifier::new(ModifierType::Multiplicative(value), ModifierCategory::Buff)
}

pub(crate) fn nullify_mod() -> Modifier {
    Modifier::new(ModifierType::Nullify, ModifierCategory::Debuff)
}

mod addition_tests;
mod clamping_tests;
mod constructor_tests;
mod multiplication_tests;
mod nullification_tests;
mod stacking_tests;
