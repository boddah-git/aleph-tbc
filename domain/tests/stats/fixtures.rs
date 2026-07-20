use domain::stat::default::{DefaultStatDomain, id::DefaultStatId, storage::default::DefaultStatStorage};
use model::{
    combatant::{Combatant, CombatantId}, enums::
        modifier_type::ModifierType
    , stat::{modifier::{Modifier, ModifierId}},
};


pub const COMBATANT_ID: CombatantId = 1;

pub const ATTACK: DefaultStatId = DefaultStatId::Proficiency(0);
pub const DEFENSE: DefaultStatId = DefaultStatId::Vs(0);

pub const BASE_ATK: f64 = 100.0;
pub const BASE_DEF: f64 = 50.0;

pub const MOD_A: ModifierId = 1;
pub const MOD_B: ModifierId = 2;

pub fn domain() -> DefaultStatDomain<DefaultStatId, DefaultStatStorage> {
    DefaultStatDomain::new([
        (
            1,
            DefaultStatStorage::new(&[100], &[BASE_ATK], &[BASE_DEF], 0.0, 1.0)
        ),
        (
            2,
            DefaultStatStorage::new(&[100], &[BASE_ATK], &[BASE_DEF], 0.0, 1.0)
        )
    ])
}

pub fn combatant() -> Combatant {
    Combatant::new(
        COMBATANT_ID,
        
    )
}

pub fn combatant_with_id(id: CombatantId) -> Combatant {
    Combatant::new(
        id,
        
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

pub fn additive_max(
    value: f64,
    stacks: usize,
    max: usize,
) -> Modifier {
    Modifier::builder(
        ModifierType::Additive(value),
    )
    .stacks(stacks)
    .max_stacks(max)
    .build()
}

pub fn multiplicative(value: f64) -> Modifier {
    Modifier::builder(
        ModifierType::Multiplicative(value),
    )
    .build()
}

pub fn setup() -> (DefaultStatDomain<DefaultStatId, DefaultStatStorage>, Combatant) {
    (domain(), combatant())
}