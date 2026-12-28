use arena::{error::ArenaError, model::Arena};
use effect::model::{Effect, EffectIdentity, RecastPolicy};
use turn::domain::sorted::SortOrder;

fn effect() -> Effect {
    Effect::new(1, [], RecastPolicy::Ignore, EffectIdentity::Global, None)
}

#[test]
fn builds_an_empty_arena_without_turns() {
    let arena = Arena::builder().build().unwrap();

    assert!(matches!(arena.current_turn(), Err(ArenaError::NoTurnOrder)));
}

#[test]
fn duplicate_effects_are_rejected() {
    let mut builder = Arena::builder();
    builder.effect(effect()).effect(effect());

    assert!(matches!(builder.build(), Err(ArenaError::Registry(_))));
}

#[test]
fn turn_order_needs_a_registered_stat() {
    let mut builder = Arena::builder();
    builder.turn_order(3, SortOrder::Descending);

    assert!(matches!(builder.build(), Err(ArenaError::UnknownStat(3))));
}
