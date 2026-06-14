use interoptopus::ffi_type;
use model::vitals::MAX_VITALS;

use crate::arena::application_types::{damage::DamageApplicationType, vital::VitalApplicationType};

mod application_types;

#[ffi_type]
#[repr(C)]
pub struct ArenaConfiguration {
    pub stat_count: u8,
    pub vital_count: u8,

    pub damage: DamageApplicationType,

    pub vitals: [VitalApplicationType; MAX_VITALS],

    pub turn_enabled: bool,
    pub turn: DamageApplicationType,
}

pub struct Arena {
    // TODO damage: Box<dyn DamageApplication>
}