use core::ids::CombatantId;

use stat::{
    domain::default::{DefaultStatDomain, id::DefaultStatId, storage::default::DefaultStatStorage},
    interface::StatDomain,
};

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

#[macro_export]
macro_rules! assert_stats {
    ($domain:expr, $combatant:expr, $( $stat:expr => $expected:expr ),+ $(,)?) => {
        $(
            crate::shared::assertions::assert_stat(
                $domain,
                $combatant,
                $stat,
                $expected,
            );
        )+
    };
}
