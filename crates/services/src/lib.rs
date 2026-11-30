//! The session, the one door for every page (ARCHITECTURE.md): holds the app's files and
//! the sheet in use, takes each edit and saves it at once, builds the views and exports,
//! and holds the texts. The bridge calls this crate only.

mod clock;
mod error;
mod i18n;
mod session;
pub mod vfx;

pub use clock::{stamp_at, Clock};
pub use companion_vfx::Stamp;
pub use error::ServiceError;
pub use i18n::{Catalogue, Language};
pub use session::Session;

#[cfg(test)]
mod tests;
