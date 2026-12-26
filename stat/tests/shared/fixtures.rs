#![allow(dead_code)]

use core::{ids::CombatantId, testing::TestCombatants};

use stat::{
    domain::default::{DefaultStatDomain, id::DefaultStatId, storage::default::DefaultStatStorage},
    model::modifier::{ModifierDefinition, ModifierId, ModifierType},
};

pub const ATTACK: DefaultStatId = DefaultStatId::Proficiency(0);
pub const DEFENSE: DefaultStatId = DefaultStatId::Vs(0);

pub const BASE_ATK: f64 = 100.0;
pub const BASE_DEF: f64 = 50.0;

pub const MOD_A: ModifierId = 1;
pub const MOD_B: ModifierId = 2;

/// Spawns two real combatants and builds a domain with both registered,
/// each with the same baseline stat storage. Returns `(domain, combatant,
/// other_combatant)`.
pub fn setup() -> (
    DefaultStatDomain<DefaultStatId, DefaultStatStorage>,
    CombatantId,
    CombatantId,
) {
    let mut combatants = TestCombatants::new();
    let [combatant, other_combatant] = combatants.spawn_n();

    let domain = DefaultStatDomain::new([
        (
            combatant,
            DefaultStatStorage::new(&[100.0], &[BASE_ATK], &[BASE_DEF], 0.0, 1.0),
        ),
        (
            other_combatant,
            DefaultStatStorage::new(&[100.0], &[BASE_ATK], &[BASE_DEF], 0.0, 1.0),
        ),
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
    ($domain:expr, $combatant:expr, $id:expr, $stats:expr, $modifier:expr) => {
        $domain
            .add_modifier($combatant, $id, $stats, $modifier)
            .unwrap();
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
