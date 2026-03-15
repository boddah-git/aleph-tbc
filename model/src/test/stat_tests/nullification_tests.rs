use crate::{
    enums::modifier_type::{ModifierCategory, ModifierType},
    stat::{Stat, modifier::Modifier},
    test::stat_tests::nullify_mod,
};

#[test]
fn nullify_sets_value_to_zero() {
    const BASE: f64 = 100.0;
    const NULLIFIED: f64 = 0.0;

    // 1. Preconditions
    let mut s = Stat::new(BASE);

    // 2. Action
    s.insert_modifier(1, nullify_mod());

    // 3. Postconditions
    assert_eq!(s.value(), NULLIFIED);
    assert!(s.is_nullified());
}

#[test]
fn removing_nullify_restores_value() {
    const BASE: f64 = 100.0;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    s.insert_modifier(1, nullify_mod());

    // 2. Action
    s.remove_modifier(&1);

    // 3. Postconditions
    assert_eq!(s.value(), BASE);
    assert!(!s.is_nullified());
}

#[test]
fn double_nullify_requires_double_removal() {
    const BASE: f64 = 100.0;
    const INITIAL_STACKS: usize = 2;
    const STACKS_TO_REMOVE: usize = 1;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    let stackable_nullify = Modifier::stackable(
        ModifierType::Nullify,
        ModifierCategory::Debuff,
        INITIAL_STACKS,
    );
    s.insert_modifier(1, stackable_nullify);
    assert!(s.is_nullified());

    // 2. Action
    s.remove_stacks(&1, STACKS_TO_REMOVE);

    // 3. Postconditions
    // One stack of nullify still remaining
    assert!(s.is_nullified());

    // 2. Action (second removal)
    s.remove_stacks(&1, STACKS_TO_REMOVE);

    // 3. Postconditions
    assert!(!s.is_nullified());
}
