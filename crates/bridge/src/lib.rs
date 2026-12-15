//! QObjects that QML uses. Thin: each forwards to a domain crate.

mod app_info;
mod call;
#[cfg(test)]
mod exposed;
mod light;
mod qt_clock;
mod session;
mod shell;
mod sucher;
mod vfx;
