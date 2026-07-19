use model::{
    effect::bank::query::EffectQuery,
    events::EventType,
};

use crate::effect_bank::{empty_bank, insert, make_instance};

#[test]
fn query_by_event_returns_correct_instances() {
    let mut bank = empty_bank();

    let e1 = make_instance(1, 100, Some(10));
    let e2 = make_instance(2, 200, Some(20));

    insert(&mut bank, e1, [EventType::OnDamageDealt]);
    insert(&mut bank, e2, [EventType::OnVitalRecovered]);

    let result: Vec<_> = bank
        .query(EffectQuery::new().event(&EventType::OnDamageDealt))
        .map(|i| i.instance_id())
        .collect();

    assert_eq!(result, vec![1]);
}
