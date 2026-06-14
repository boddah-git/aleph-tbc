use interoptopus::ffi_type;

#[ffi_type]
#[repr(u8)]
pub enum DamageApplicationType {
    Default = 0,
}