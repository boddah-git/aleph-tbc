use model::{enums::modifier_type::ModifierType, stat::modifier::Modifier};

pub(crate) fn buff_mod(value: f64) -> Modifier {
    Modifier::builder(ModifierType::Additive(value)).build()
}

pub(crate) fn mul_mod(value: f64) -> Modifier {
    Modifier::builder(ModifierType::Multiplicative(value)).build()
}

pub(crate) fn nullify_mod() -> Modifier {
    Modifier::builder(ModifierType::Nullify).build()
}

mod addition_tests;
mod clamping_tests;
mod constructor_tests;
mod multiplication_tests;
mod nullification_tests;
mod stacking_tests;
