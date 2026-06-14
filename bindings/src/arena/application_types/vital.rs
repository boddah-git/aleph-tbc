use interoptopus::ffi_type;

#[ffi_type]
#[repr(u8)]
pub enum VitalApplicationType {
    Health = 0,
    Shield = 1,
    Stamina = 2,
    Poise = 3,
}