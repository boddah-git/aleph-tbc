mod shared;

use crate::shared::fixtures::*;
use aleph_core::ids::CombatantId;
use turn::{
    domain::sorted::{SortOrder, SortedTurnDomain},
    error::TurnError,
    interface::TurnDomain,
};

#[test]
fn advances_to_the_following_combatant() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);

    // Act
    domain.next().unwrap();

    // Assert
    assert_eq!(domain.peek_current(), Ok(mid));
    assert_eq!(queue(&domain), [mid, slow, fast]);
}

#[test]
fn wraps_to_the_first_combatant_after_a_round() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);

    // Act
    for _ in 0..3 {
        domain.next().unwrap();
    }

    // Assert
    assert_eq!(queue(&domain), [fast, mid, slow]);
}

#[test]
fn new_round_uses_current_values() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    domain.next().unwrap();
    domain.next().unwrap();
    add_speed(&stats, slow, 100.0);

    // Act
    domain.next().unwrap();

    // Assert
    assert_eq!(queue(&domain), [slow, fast, mid]);
}

#[test]
fn empty_domain_returns_error() {
    // Arrange
    let (stats, []) = stats([]);
    let mut domain = domain(&stats, &[]);

    // Act
    let result = domain.next();

    // Assert
    assert_eq!(result, Err(TurnError::NoCombatants));
}

#[test]
fn failed_new_round_keeps_the_current_turn() {
    // Arrange
    let known = std::rc::Rc::new(std::cell::Cell::new(true));
    let flag = known.clone();
    let mut combatants = aleph_core::testing::TestCombatants::new();
    let ids: [CombatantId; 2] = combatants.spawn_n();
    let mut domain = SortedTurnDomain::new(ids, SortOrder::Descending, move |_| {
        flag.get().then_some(1.0)
    })
    .unwrap();
    domain.next().unwrap();
    known.set(false);

    // Act
    let result = domain.next();

    // Assert
    assert!(matches!(result, Err(TurnError::CombatantNotFound(_))));
    assert_eq!(domain.peek_current(), Ok(ids[1]));
}
