//! The time source. The platform implements it (Qt knows the device's time zone); the
//! crate never reads the system clock itself.

use std::fmt::Debug;

use companion_vfx::Stamp;

/// "Now", with the offset of the device's time zone.
pub trait Clock: Debug {
    fn now(&self) -> Stamp;
}
