use domain::modifier::default::DefaultModifierDomain;
use model::{
    combat_stats::CombatStats, combatant::{Combatant, CombatantId}, enums::{
        modifier_type::ModifierType,
        stat_type::StatType,
    }, stat::modifier::{Modifier, ModifierId}, vitals::Vitals,
};


pub const COMBATANT_ID: CombatantId = 1;

pub const ATTACK: StatType = StatType::Stat(0);
pub const DEFENSE: StatType = StatType::Stat(1);

pub const BASE_ATK: f64 = 100.0;
pub const BASE_DEF: f64 = 50.0;

pub const MOD_A: ModifierId = 1;
pub const MOD_B: ModifierId = 2;
pub const MOD_C: ModifierId = 3;

pub fn domain() -> DefaultModifierDomain {
    DefaultModifierDomain::new()
}

pub fn combatant() -> Combatant {
    Combatant::new(
        COMBATANT_ID,
        Vitals::new(&[100.0], 0, 1),
        CombatStats::new(
            &[100.0],
            &[
                BASE_ATK, // Attack
                BASE_DEF,  // Defense
            ],
            &[100.0],
            &[100.0],
        ),
        vec![],
    )
}

pub fn additive(value: f64) -> Modifier {
    Modifier::builder(
        ModifierType::Additive(value),
    )
    .build()
}

pub fn additive_stacks(
    value: f64,
    stacks: usize,
) -> Modifier {
    Modifier::builder(
        ModifierType::Additive(value),
    )
    .stacks(stacks)
    .build()
}

// pub fn additive_max(
//     value: f64,
//     stacks: usize,
//     max: usize,
// ) -> Modifier {
//     Modifier::builder(
//         ModifierType::Additive(value),
//     )
//     .stacks(stacks)
//     .max_stacks(max)
//     .build()
// }

pub fn multiplicative(value: f64) -> Modifier {
    Modifier::builder(
        ModifierType::Multiplicative(value),
    )
    .build()
}

pub fn multiplicative_stacks(
    value: f64,
    stacks: usize,
) -> Modifier {
    Modifier::builder(
        ModifierType::Multiplicative(value),
    )
    .stacks(stacks)
    .build()
}

// pub fn nullify() -> Modifier {
//     Modifier::builder(
//         ModifierType::Nullify,
//     )
//     .build()
// }

// pub fn nullify_stacks(
//     stacks: usize,
// ) -> Modifier {
//     Modifier::builder(
//         ModifierType::Nullify,
//     )
//     .stacks(stacks)
//     .build()
// }

pub fn setup() -> (DefaultModifierDomain, Combatant) {
    (domain(), combatant())
}