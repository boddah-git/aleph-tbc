mod shared;

use crate::shared::fixtures::*;
use turn::interface::TurnDomain;

#[test]
fn adding_the_same_combatant_twice_changes_nothing() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    domain.next().unwrap();

    // Act
    domain.add_combatant(fast).unwrap();

    // Assert
    assert_eq!(queue(&domain), [mid, slow, fast]);
}

#[test]
fn resorting_twice_matches_resorting_once() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    add_speed(&stats, slow, 15.0);
    domain.resort().unwrap();
    let once = queue(&domain);

    // Act
    domain.resort().unwrap();

    // Assert
    assert_eq!(queue(&domain), once);
}
