mod shared;

use crate::shared::fixtures::*;
use std::{cell::Cell, rc::Rc};

use aleph_core::{ids::CombatantId, testing::TestCombatants};
use turn::{
    domain::sorted::{SortOrder, SortedTurnDomain},
    error::TurnError,
    interface::TurnDomain,
};

#[test]
fn failed_add_is_rolled_back_when_resorting_fails() {
    // Arrange
    let mut combatants = TestCombatants::new();
    let [a, b, c]: [CombatantId; 3] = combatants.spawn_n();
    let b_known = Rc::new(Cell::new(true));
    let flag = b_known.clone();
    let mut domain = SortedTurnDomain::new([a, b], SortOrder::Descending, move |id| {
        (id != b || flag.get()).then_some(1.0)
    })
    .unwrap();
    b_known.set(false);

    // Act
    let result = domain.add_combatant(c);

    // Assert
    assert_eq!(result, Err(TurnError::CombatantNotFound(b)));
    assert_eq!(queue(&domain), [a, b]);
    b_known.set(true);
    domain.resort().unwrap();
    assert_eq!(queue(&domain), [a, b]);
}
