use model::events::Event;

pub trait EventDomain {
    fn emit(event: Event);
}