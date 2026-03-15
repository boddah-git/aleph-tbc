use crate::{
    enums::modifier_type::{ModifierCategory, ModifierType},
    stat::{Stat, modifier::Modifier},
};

#[test]
fn add_stacks_increases_effect() {
    const BASE: f64 = 100.0;
    const BONUS_PER_STACK: f64 = 10.0;
    const INITIAL_STACKS: usize = 1;
    const STACKS_TO_ADD: usize = 2;
    const EXPECTED_AFTER_ADD: f64 =
        BASE + BONUS_PER_STACK * (INITIAL_STACKS + STACKS_TO_ADD) as f64;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    let stackable = Modifier::stackable(
        ModifierType::Additive(BONUS_PER_STACK),
        ModifierCategory::Buff,
        INITIAL_STACKS,
    );
    s.insert_modifier(1, stackable);
    assert_eq!(s.value(), BASE + BONUS_PER_STACK * INITIAL_STACKS as f64);

    // 2. Action
    s.add_stacks(&1, STACKS_TO_ADD);

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED_AFTER_ADD);
}

#[test]
fn remove_stacks_decreases_effect() {
    const BASE: f64 = 100.0;
    const BONUS_PER_STACK: f64 = 10.0;
    const INITIAL_STACKS: usize = 5;
    const STACKS_TO_REMOVE: usize = 2;
    const REMAINING_STACKS: usize = INITIAL_STACKS - STACKS_TO_REMOVE;
    const EXPECTED_AFTER_REMOVE: f64 = BASE + BONUS_PER_STACK * REMAINING_STACKS as f64;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    let stackable = Modifier::stackable(
        ModifierType::Additive(BONUS_PER_STACK),
        ModifierCategory::Buff,
        INITIAL_STACKS,
    );
    s.insert_modifier(1, stackable);
    assert_eq!(s.value(), BASE + BONUS_PER_STACK * INITIAL_STACKS as f64);

    // 2. Action
    s.remove_stacks(&1, STACKS_TO_REMOVE);

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED_AFTER_REMOVE);
}

#[test]
fn stacks_respect_max_stack_limit() {
    const BASE: f64 = 0.0;
    const BONUS_PER_STACK: f64 = 10.0;
    const INITIAL_STACKS: usize = 1;
    const MAX_STACKS: usize = 3;
    const STACKS_TO_ADD: usize = 10;
    const EXPECTED: f64 = BONUS_PER_STACK * MAX_STACKS as f64;

    // 1. Preconditions
    let mut s = Stat::new(BASE);
    let capped = Modifier::with_max_stacks(
        ModifierType::Additive(BONUS_PER_STACK),
        ModifierCategory::Buff,
        INITIAL_STACKS,
        MAX_STACKS,
    );
    s.insert_modifier(1, capped);

    // 2. Action
    s.add_stacks(&1, STACKS_TO_ADD); // exceeds cap, should clamp to MAX_STACKS

    // 3. Postconditions
    assert_eq!(s.value(), EXPECTED);
}

#[test]
fn set_base_updates_value() {
    const INITIAL_BASE: f64 = 50.0;
    const NEW_BASE: f64 = 200.0;

    // 1. Preconditions
    let mut s = Stat::new(INITIAL_BASE);
    assert_eq!(s.base(), INITIAL_BASE);

    // 2. Action
    s.set_base(NEW_BASE);

    // 3. Postconditions
    assert_eq!(s.base(), NEW_BASE);
    assert_eq!(s.value(), NEW_BASE);
}
