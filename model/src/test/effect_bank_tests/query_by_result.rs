use crate::{
    effect::bank::query::EffectQuery,
    events::EventType,
    test::effect_bank_tests::{empty_bank, insert, make_instance},
};

#[test]
fn query_by_effect_filters_correctly() {
    let mut bank = empty_bank();

    insert(
        &mut bank,
        make_instance(1, 100, None),
        [EventType::OnBattleStart],
    );
    insert(
        &mut bank,
        make_instance(2, 200, None),
        [EventType::OnDamageDealt],
    );

    let result: Vec<_> = bank
        .query(EffectQuery::new().effect(&100))
        .map(|i| i.instance_id())
        .collect();

    assert_eq!(result, vec![1]);
}
