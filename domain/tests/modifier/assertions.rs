use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
};

pub fn assert_stat(
    combatant: &Combatant,
    stat: StatType,
    expected: f64,
) {
    let value = combatant.stat_value(stat);

    assert!(
        (value - expected).abs() < f64::EPSILON,
        "Expected {:?} to equal {}, got {}",
        stat,
        expected,
        value,
    );
}

// pub fn assert_stat_changed(
//     combatant: &Combatant,
//     stat: StatType,
//     original: f64,
// ) {
//     let value = combatant.stat_value(stat);

//     assert_ne!(
//         value,
//         original,
//         "Expected {:?} to change from {}",
//         stat,
//         original,
//     );
// }

// pub fn assert_stat_unchanged(
//     combatant: &Combatant,
//     stat: StatType,
//     expected: f64,
// ) {
//     assert_eq!(
//         combatant.stat_value(stat),
//         expected,
//         "{:?} unexpectedly changed",
//         stat,
//     );
// }