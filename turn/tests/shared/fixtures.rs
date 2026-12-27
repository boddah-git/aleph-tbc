#![allow(dead_code)]

use std::{cell::RefCell, rc::Rc};

use aleph_core::{ids::CombatantId, testing::TestCombatants};
use stat::{
    domain::modifier::ModifierStatDomain,
    interface::StatDomain,
    model::{
        Stat,
        modifier::{ModifierDefinition, ModifierId, ModifierType},
    },
};
use turn::{
    domain::sorted::{SortOrder, SortedTurnDomain},
    interface::TurnDomain,
};

pub const HASTE: ModifierId = 1;

pub type Speed = Rc<RefCell<ModifierStatDomain>>;

/// Spawns one combatant per speed. The ids are returned in the same order.
pub fn stats<const N: usize>(speeds: [f64; N]) -> (Speed, [CombatantId; N]) {
    let mut combatants = TestCombatants::new();
    let ids: [CombatantId; N] = combatants.spawn_n();

    let speeds = ids.into_iter().zip(speeds.map(Stat::new));

    (Rc::new(RefCell::new(ModifierStatDomain::new(speeds))), ids)
}

pub fn domain_with_order(
    stats: &Speed,
    combatants: &[CombatantId],
    order: SortOrder,
) -> SortedTurnDomain {
    let stats = Rc::clone(stats);

    SortedTurnDomain::new(combatants.iter().copied(), order, move |id| {
        stats.borrow().get(id).ok()
    })
    .unwrap()
}

/// Fastest first.
pub fn domain(stats: &Speed, combatants: &[CombatantId]) -> SortedTurnDomain {
    domain_with_order(stats, combatants, SortOrder::Descending)
}

pub fn add_speed(stats: &Speed, combatant: CombatantId, amount: f64) {
    let definition = ModifierDefinition::builder(ModifierType::Additive(amount)).build();

    stats
        .borrow_mut()
        .add_modifier(combatant, HASTE, definition)
        .unwrap();
}

pub fn queue(domain: &SortedTurnDomain) -> Vec<CombatantId> {
    domain.iter().collect()
}
