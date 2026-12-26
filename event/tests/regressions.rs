use event::{domain::EventDomain, error::EventError, interface::EventBus};

#[test]
fn a_chain_of_children_stops_at_the_depth_limit() {
    let mut bus = EventDomain::new().with_max_depth(2);
    let mut id = bus.emit(());

    for _ in 0..2 {
        let child = bus.emit_child(()).unwrap();
        bus.acknowledge(id).unwrap();
        id = child;
    }

    assert!(matches!(
        bus.emit_child(()),
        Err(EventError::EventLimitExceeded)
    ));
    assert_eq!(bus.pending_len(), 1);
}
