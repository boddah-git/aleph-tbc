use interoptopus::ffi_type;

#[ffi_type]
#[repr(u8)]
pub enum TurnApplicationType {
    Initiative = 0,
    RoundRobin = 1,
}