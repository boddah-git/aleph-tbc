mod shared;

use crate::shared::fixtures::*;
use aleph_core::testing::fake_combatant_id;
use turn::{error::TurnError, interface::TurnDomain};

#[test]
fn adds_to_an_empty_domain() {
    // Arrange
    let (stats, [a]) = stats([10.0]);
    let mut domain = domain(&stats, &[]);

    // Act
    domain.add_combatant(a).unwrap();

    // Assert
    assert_eq!(domain.peek_current(), Ok(a));
}

#[test]
fn newcomer_is_sorted_among_those_waiting() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast]);

    // Act
    domain.add_combatant(mid).unwrap();

    // Assert
    assert_eq!(queue(&domain), [fast, mid, slow]);
}

#[test]
fn faster_newcomer_acts_next_without_taking_the_current_turn() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, mid]);

    // Act
    domain.add_combatant(fast).unwrap();

    // Assert
    assert_eq!(queue(&domain), [mid, fast, slow]);
}

#[test]
fn unknown_combatant_is_not_added() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    let unknown = fake_combatant_id(98);

    // Act
    let result = domain.add_combatant(unknown);

    // Assert
    assert_eq!(result, Err(TurnError::CombatantNotFound(unknown)));
    assert_eq!(queue(&domain), [fast, mid, slow]);
}
