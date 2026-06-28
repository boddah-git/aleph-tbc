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
    ($domain:expr, $combatant:expr, $id:expr, $stats:expr, $modifier:expr) => {
        $domain
            .add_modifier(
                &mut $combatant,
                $id,
                $stats,
                $modifier,
            )
            .unwrap();
    };
}

macro_rules! remove {
    ($domain:expr, $combatant:expr, $id:expr) => {
        $domain
            .remove_modifier(
                &mut $combatant,
                $id,
            )
            .unwrap();
    };
}

macro_rules! add_stacks {
    ($domain:expr, $combatant:expr, $id:expr, $stacks:expr) => {
        $domain
            .add_stacks(
                &mut $combatant,
                $id,
                $stacks,
            )
            .unwrap();
    };
}

macro_rules! remove_stacks {
    ($domain:expr, $combatant:expr, $id:expr, $stacks:expr) => {
        $domain
            .remove_stacks(
                &mut $combatant,
                $id,
                $stacks,
            )
            .unwrap();
    };
}

mod add;
mod remove;
// mod remove_all;
// mod remove_stat;
mod stacking;
mod interactions;
// mod multi_stat;
mod idempotency;
// mod regression;