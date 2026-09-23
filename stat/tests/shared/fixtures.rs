use core::ids::CombatantId;

use slotmap::KeyData;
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

fn combatant_id() -> CombatantId {
    KeyData::from_ffi(1).into()
}

fn other_combatant_id() -> CombatantId {
    KeyData::from_ffi(2).into()
}

pub fn domain() -> DefaultStatDomain<DefaultStatId, DefaultStatStorage> {
    DefaultStatDomain::new([
        (
            combatant_id(),
            DefaultStatStorage::new(&[100], &[BASE_ATK], &[BASE_DEF], 0.0, 1.0),
        ),
        (
            other_combatant_id(),
            DefaultStatStorage::new(&[100], &[BASE_ATK], &[BASE_DEF], 0.0, 1.0),
        ),
    ])
}

pub fn combatant() -> CombatantId {
    combatant_id()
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

pub fn setup() -> (
    DefaultStatDomain<DefaultStatId, DefaultStatStorage>,
    CombatantId,
) {
    (domain(), combatant())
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
