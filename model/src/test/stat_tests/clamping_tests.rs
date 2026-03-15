use crate::{
    enums::modifier_type::{ModifierCategory, ModifierType},
    stat::{Stat, modifier::Modifier},
    test::stat_tests::buff_mod,
};

#[test]
fn value_never_goes_below_min() {
    const BASE: f64 = 10.0;
    const PENALTY: f64 = -50.0;
    const EXPECTED_MIN: f64 = 0.0;

    // 1. Preconditions
    let mut s = Stat::new(BASE); // default min_value = 0

    // 2. Action
    s.insert_modifier(
        1,
        Modifier::new(ModifierType::Additive(PENALTY), ModifierCategory::Debuff),
    );

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED_MIN);
}

#[test]
fn value_never_exceeds_max() {
    const BASE: f64 = 50.0;
    const MAX: f64 = 100.0;
    const BONUS: f64 = 200.0;

    // 1. Preconditions
    let mut s = Stat::with_max(BASE, MAX);

    // 2. Action
    s.insert_modifier(1, buff_mod(BONUS));

    // 3. Postconditions
    assert_eq!(s.value(), MAX);
}
