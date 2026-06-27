mod assertions;
mod fixtures;

macro_rules! assert_stats {
    ($combatant:expr, $( $stat:expr => $expected:expr ),+ $(,)?) => {
        $(
            crate::modifier::assertions::assert_stat(
                $combatant,
                $stat,
                $expected,
            );
        )+
    };
}

macro_rules! add {
    ($domain:expr, $combatant:expr, $id:expr, $stat:expr, $modifier:expr) => {
        $domain
            .add_modifier(
                &mut $combatant,
                $id,
                $stat,
                $modifier,
            )
            .unwrap();
    };
}

macro_rules! remove {
    ($domain:expr, $combatant:expr, $id:expr, $scope:expr, $amount:expr) => {
        $domain
            .remove_modifier(
                &mut $combatant,
                $id,
                $scope,
                $amount,
            )
            .unwrap();
    };
}

mod add;
mod remove_all;
mod remove_stat;
mod stacking;
mod multi_stat;
mod idempotency;
mod regression;