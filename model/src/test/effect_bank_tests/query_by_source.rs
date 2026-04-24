use crate::{
    effect::bank::query::EffectQuery,
    events::EventType,
    test::effect_bank_tests::{empty_bank, insert, make_instance},
};

#[test]
fn query_by_source_filters_correctly() {
    let mut bank = empty_bank();

    insert(
        &mut bank,
        make_instance(1, 100, Some(10)),
        [EventType::OnBattleStart],
    );
    insert(
        &mut bank,
        make_instance(2, 100, Some(20)),
        [EventType::OnBattleStart],
    );

    let result: Vec<_> = bank
        .query(EffectQuery::new().source(&10))
        .map(|i| i.instance_id())
        .collect();

    assert_eq!(result, vec![1]);
}
