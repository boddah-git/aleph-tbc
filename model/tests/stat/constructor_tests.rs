use model::stat::Stat;


#[test]
fn new_stat_has_correct_base() {
    const BASE: f64 = 100.0;

    // 1. Preconditions
    let s = Stat::new(BASE);

    // 2. Action
    let base = s.base();
    let value = s.value();

    // 3. Postconditions
    assert_eq!(base, BASE);
    assert_eq!(value, BASE);
}

#[test]
fn new_stat_has_min_zero() {
    const BASE: f64 = 50.0;
    const EXPECTED_MIN: f64 = 0.0;

    // 1. Preconditions
    let s = Stat::new(BASE);

    // 2. Action
    let min = s.min_value();
    let max = s.max_value();

    // 3. Postconditions
    assert_eq!(min, Some(EXPECTED_MIN));
    assert_eq!(max, None);
}

#[test]
fn with_bounds_clamps_correctly() {
    const BASE: f64 = 5.0;
    const MIN: f64 = 10.0;
    const MAX: f64 = 20.0;

    // 1. Preconditions
    let s = Stat::with_bounds(BASE, Some(MIN), Some(MAX));

    // 2. Action
    let value = s.value();

    // 3. Postconditions
    // base (5) is below min (10) → should clamp to MIN
    assert_eq!(value, MIN);
}

#[test]
fn with_max_clamps_base_above_max() {
    const BASE: f64 = 200.0;
    const MAX: f64 = 100.0;

    // 1. Preconditions
    let s = Stat::with_bounds(BASE, None, Some(MAX));

    // 2. Action
    let value = s.value();

    // 3. Postconditions
    assert_eq!(value, MAX);
}

#[test]
fn with_min_clamps_base_below_min() {
    const BASE: f64 = -5.0;
    const MIN: f64 = 0.0;

    // 1. Preconditions
    let s = Stat::with_bounds(BASE, Some(MIN), None);

    // 2. Action
    let value = s.value();

    // 3. Postconditions
    assert_eq!(value, MIN);
}
