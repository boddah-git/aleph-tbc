use crate::{
    enums::modifier_type::{ModifierCategory, ModifierType},
    stat::{Stat, modifier::Modifier},
    test::stat_tests::buff_mod,
};

#[test]
fn additive_modifier_adds_to_value() {
    const BASE: f64 = 100.0;
    const BONUS: f64 = 20.0;
    const EXPECTED: f64 = BASE + BONUS;

    // 1. Preconditions
    let mut s = Stat::new(BASE);

    // 2. Action
    s.insert_modifier(1, buff_mod(BONUS));

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED);
}

#[test]
fn removing_additive_modifier_restores_value() {
    const BASE: f64 = 100.0;
    const BONUS: f64 = 20.0;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    s.insert_modifier(1, buff_mod(BONUS));

    // 2. Action
    s.remove_modifier(&1);

    // 3. Postconditions
    assert_eq!(s.value(), BASE);
}

#[test]
fn multiple_additive_modifiers_stack() {
    const BASE: f64 = 100.0;
    const BONUS_A: f64 = 10.0;
    const BONUS_B: f64 = 15.0;
    const EXPECTED: f64 = BASE + BONUS_A + BONUS_B;

    // 1. Preconditions
    let mut s = Stat::new(BASE);

    // 2. Action
    s.insert_modifier(1, buff_mod(BONUS_A));
    s.insert_modifier(2, buff_mod(BONUS_B));

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED);
}

#[test]
fn negative_additive_modifier_reduces_value() {
    const BASE: f64 = 100.0;
    const PENALTY: f64 = -30.0;
    const EXPECTED: f64 = BASE + PENALTY;

    // 1. Preconditions
    let mut s = Stat::new(BASE);

    // 2. Action
    s.insert_modifier(
        1,
        Modifier::new(ModifierType::Additive(PENALTY), ModifierCategory::Debuff),
    );

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED);
}
