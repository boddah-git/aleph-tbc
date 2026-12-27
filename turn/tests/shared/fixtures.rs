#![allow(dead_code)]

use std::{cell::RefCell, rc::Rc};

use aleph_core::{ids::CombatantId, testing::TestCombatants};
use stat::{
    domain::modifier::{ModifierStatDomain, id::RpgStatId, storage::rpg::RpgStatStorage},
    interface::StatDomain,
    model::modifier::{ModifierDefinition, ModifierId, ModifierType},
};
use turn::{
    domain::sorted::{SortOrder, SortedTurnDomain},
    interface::TurnDomain,
};

pub const SPEED: RpgStatId = RpgStatId::Proficiency(0);
pub const HASTE: ModifierId = 1;

pub type Stats = Rc<RefCell<ModifierStatDomain<RpgStatId, RpgStatStorage>>>;

/// Spawns one combatant per speed. The ids are returned in the same order.
pub fn stats<const N: usize>(speeds: [f64; N]) -> (Stats, [CombatantId; N]) {
    let mut combatants = TestCombatants::new();
    let ids: [CombatantId; N] = combatants.spawn_n();

    let storages = ids.into_iter().zip(speeds).map(|(id, speed)| {
        (
            id,
            RpgStatStorage::new(&[100.0], &[speed], &[0.0], 0.0, 1.0),
        )
    });

    (
        Rc::new(RefCell::new(ModifierStatDomain::new(storages))),
        ids,
    )
}

pub fn domain_with_order(
    stats: &Stats,
    combatants: &[CombatantId],
    order: SortOrder,
) -> SortedTurnDomain {
    let stats = Rc::clone(stats);

    SortedTurnDomain::new(combatants.iter().copied(), order, move |id| {
        stats.borrow().get_stat(id, SPEED).ok()
    })
    .unwrap()
}

/// Fastest first.
pub fn domain(stats: &Stats, combatants: &[CombatantId]) -> SortedTurnDomain {
    domain_with_order(stats, combatants, SortOrder::Descending)
}

pub fn add_speed(stats: &Stats, combatant: CombatantId, amount: f64) {
    let definition = ModifierDefinition::builder(ModifierType::Additive(amount)).build();

    stats
        .borrow_mut()
        .add_modifier(combatant, HASTE, &[SPEED], definition)
        .unwrap();
}

pub fn queue(domain: &SortedTurnDomain) -> Vec<CombatantId> {
    domain.iter().collect()
}
