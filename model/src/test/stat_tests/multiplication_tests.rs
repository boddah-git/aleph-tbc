use crate::{
    stat::Stat,
    test::stat_tests::{buff_mod, mul_mod},
};

#[test]
fn multiplicative_modifier_scales_value() {
    const BASE: f64 = 100.0;
    const MULTIPLIER: f64 = 2.0;
    const EXPECTED: f64 = BASE * MULTIPLIER;

    // 1. Preconditions
    let mut s = Stat::new(BASE);

    // 2. Action
    s.insert_modifier(1, mul_mod(MULTIPLIER));

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED);
}

#[test]
fn removing_multiplicative_modifier_restores_value() {
    const BASE: f64 = 100.0;
    const MULTIPLIER: f64 = 2.0;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    s.insert_modifier(1, mul_mod(MULTIPLIER));

    // 2. Action
    s.remove_modifier(&1);

    // 3. Postconditions
    assert_eq!(s.value(), BASE);
}

#[test]
fn additive_then_multiplicative_order() {
    // Formula: (base + sum) * product
    const BASE: f64 = 100.0;
    const ADDITIVE_BONUS: f64 = 50.0;
    const MULTIPLIER: f64 = 2.0;
    const EXPECTED: f64 = (BASE + ADDITIVE_BONUS) * MULTIPLIER;

    // 1. Preconditions
    let mut s = Stat::new(BASE);

    // 2. Action
    s.insert_modifier(1, buff_mod(ADDITIVE_BONUS));
    s.insert_modifier(2, mul_mod(MULTIPLIER));

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED);
}
