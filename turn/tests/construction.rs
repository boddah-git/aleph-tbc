mod shared;

use crate::shared::fixtures::*;
use aleph_core::testing::fake_combatant_id;
use turn::{
    domain::sorted::{SortOrder, SortedTurnDomain},
    error::TurnError,
    interface::TurnDomain,
};

#[test]
fn sorts_descending() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);

    // Act
    let domain = domain(&stats, &[slow, fast, mid]);

    // Assert
    assert_eq!(queue(&domain), [fast, mid, slow]);
}

#[test]
fn sorts_ascending() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);

    // Act
    let domain = domain_with_order(&stats, &[slow, fast, mid], SortOrder::Ascending);

    // Assert
    assert_eq!(queue(&domain), [slow, mid, fast]);
}

#[test]
fn ties_keep_the_order_given() {
    // Arrange
    let (stats, ids) = stats([5.0; 6]);

    // Act & Assert
    for _ in 0..50 {
        assert_eq!(queue(&domain(&stats, &ids)), ids);
    }
}

#[test]
fn duplicate_combatants_appear_once() {
    // Arrange
    let (stats, [a, b]) = stats([20.0, 10.0]);

    // Act
    let domain = domain(&stats, &[a, b, a]);

    // Assert
    assert_eq!(queue(&domain), [a, b]);
}

#[test]
fn unknown_combatant_returns_error() {
    // Arrange
    let unknown = fake_combatant_id(98);

    // Act
    let result = SortedTurnDomain::new([unknown], SortOrder::Descending, |_| None);

    // Assert
    assert!(matches!(
        result,
        Err(TurnError::CombatantNotFound(id)) if id == unknown
    ));
}

#[test]
fn empty_domain_has_no_current_combatant() {
    // Arrange
    let (stats, []) = stats([]);

    // Act
    let domain = domain(&stats, &[]);

    // Assert
    assert_eq!(domain.peek_current(), Err(TurnError::NoCombatants));
    assert!(queue(&domain).is_empty());
}
