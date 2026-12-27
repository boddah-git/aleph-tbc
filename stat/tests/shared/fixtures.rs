#![allow(dead_code)]

use aleph_core::{ids::CombatantId, testing::TestCombatants};

use stat::{
    domain::modifier::ModifierStatDomain,
    model::{
        Stat,
        modifier::{ModifierDefinition, ModifierId, ModifierType},
    },
};

pub const BASE: f64 = 100.0;

pub const MOD_A: ModifierId = 1;
pub const MOD_B: ModifierId = 2;

/// Spawns two real combatants and builds a domain for one stat, with both
/// registered at the same base value. Returns `(domain, combatant,
/// other_combatant)`.
pub fn setup() -> (ModifierStatDomain, CombatantId, CombatantId) {
    let mut combatants = TestCombatants::new();
    let [combatant, other_combatant] = combatants.spawn_n();

    let domain = ModifierStatDomain::new([
        (combatant, Stat::new(BASE)),
        (other_combatant, Stat::new(BASE)),
    ]);

    (domain, combatant, other_combatant)
}

pub fn additive(value: f64) -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Additive(value)).build()
}

pub fn additive_max(value: f64, max: usize) -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Additive(value))
        .max_stacks(max)
        .build()
}

pub fn multiplicative(value: f64) -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Multiplicative(value)).build()
}

#[macro_export]
macro_rules! add {
    ($domain:expr, $combatant:expr, $id:expr, $modifier:expr) => {
        $domain.add_modifier($combatant, $id, $modifier).unwrap();
    };
}

#[macro_export]
macro_rules! remove {
    ($domain:expr, $combatant:expr, $id:expr) => {
        $domain.remove_modifier($combatant, $id).unwrap();
    };
}

#[macro_export]
macro_rules! add_stacks {
    ($domain:expr, $combatant:expr, $id:expr, $stacks:expr) => {
        $domain.add_stacks($combatant, $id, $stacks).unwrap();
    };
}

#[macro_export]
macro_rules! remove_stacks {
    ($domain:expr, $combatant:expr, $id:expr, $stacks:expr) => {
        $domain.remove_stacks($combatant, $id, $stacks).unwrap();
    };
}
