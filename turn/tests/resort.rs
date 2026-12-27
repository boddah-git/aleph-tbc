mod shared;

use crate::shared::fixtures::*;
use turn::interface::TurnDomain;

#[test]
fn reorders_those_waiting_immediately() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    add_speed(&stats, slow, 15.0);

    // Act
    domain.resort().unwrap();

    // Assert
    assert_eq!(queue(&domain), [fast, slow, mid]);
}

#[test]
fn does_not_take_the_current_turn_away() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    add_speed(&stats, slow, 100.0);

    // Act
    domain.resort().unwrap();

    // Assert
    assert_eq!(domain.peek_current(), Ok(fast));
    assert_eq!(queue(&domain), [fast, slow, mid]);
}

#[test]
fn does_not_give_a_second_turn_this_round() {
    // Arrange
    let (stats, [slow, fast, mid]) = stats([10.0, 30.0, 20.0]);
    let mut domain = domain(&stats, &[slow, fast, mid]);
    domain.next().unwrap();
    add_speed(&stats, fast, -25.0);

    // Act
    domain.resort().unwrap();
    domain.next().unwrap();

    // Assert
    assert_eq!(domain.peek_current(), Ok(slow));
    domain.next().unwrap();
    assert_eq!(queue(&domain), [mid, slow, fast]);
}

#[test]
fn empty_domain_is_a_noop() {
    // Arrange
    let (stats, []) = stats([]);
    let mut domain = domain(&stats, &[]);

    // Act
    let result = domain.resort();

    // Assert
    assert_eq!(result, Ok(()));
}
