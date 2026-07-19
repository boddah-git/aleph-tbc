use model::{
    effect::bank::query::EffectQuery,
    events::EventType,
};

use crate::effect_bank::{empty_bank, insert, make_instance};

#[test]
fn query_event_not_present_returns_empty() {
    let mut bank = empty_bank();

    insert(&mut bank, make_instance(1, 100, None), [EventType::OnVitalRecovered]);

    let result: Vec<_> = bank
        .query(EffectQuery::new().event(&EventType::OnDamageDealt))
        .collect();

    assert!(result.is_empty());
}

#[test]
fn source_none_is_handled_correctly() {
    let mut bank = empty_bank();

    insert(&mut bank, make_instance(1, 100, None), [EventType::OnVitalRecovered]);

    let result: Vec<_> = bank.query(EffectQuery::new().source(&10)).collect();

    assert!(result.is_empty());
}

#[test]
fn query_results_always_match_filters() {
    let mut bank = empty_bank();

    insert(
        &mut bank,
        make_instance(1, 100, Some(10)),
        [EventType::OnDamageDealt],
    );
    insert(
        &mut bank,
        make_instance(2, 200, Some(20)),
        [EventType::OnVitalRecovered],
    );

    let query = EffectQuery::new()
        .event(&EventType::OnDamageDealt)
        .effect(&100)
        .source(&10);

    for inst in bank.query(query) {
        assert_eq!(inst.effect_id(), 100);
        assert_eq!(inst.source_id(), Some(10));
    }
}
