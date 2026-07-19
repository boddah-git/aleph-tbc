mod assertions;
mod fixtures;

macro_rules! assert_stats {
    ($domain:expr, $combatant:expr, $( $stat:expr => $expected:expr ),+ $(,)?) => {
        $(
            crate::stats::assertions::assert_stat(
                $domain,
                $combatant.id(),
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
                $combatant.id(),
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
                $combatant.id(),
                $id,
            )
            .unwrap();
    };
}

macro_rules! add_stacks {
    ($domain:expr, $combatant:expr, $id:expr, $stacks:expr) => {
        $domain
            .add_stacks(
                $combatant.id(),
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
                $combatant.id(),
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