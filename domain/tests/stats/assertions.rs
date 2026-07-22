use domain::stat::default::{
    DefaultStatDomain, id::DefaultStatId, storage::default::DefaultStatStorage,
};
use interfaces::domain::stat::StatDomain;
use model::combatant::CombatantId;

pub fn assert_stat(
    domain: &DefaultStatDomain<DefaultStatId, DefaultStatStorage>,
    combatant: CombatantId,
    stat: DefaultStatId,
    expected: f64,
) {
    let value = domain.get_stat(combatant, stat).expect("Value not found");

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
