//! The light module: the data and the rules of measuring a greenscreen with the phone's camera.
//!
//! ```text
//! frame (coarse grid, linear light) ──► wall()  which cells are the screen, each in stops from
//!                                  │            its middle; how even, where it is off
//!                                  ├──► card()  how bright the grey card in the middle is
//!                                  └──► response()  does one stop read as one stop?
//! wall against card ──► key_state()             setup, kept measurements ──► Book
//!                                               views and checks of a project ──► Settings
//! ```
//! Every brightness is a level: stops on the scene's own scale (the picture's brightness without
//! the camera's exposure), so a card and a wall measured at two exposures compare.

mod book;
mod chain;
mod frame;
mod frames;
mod look;
mod material;
mod own_template;
mod settings;
mod templates;
mod wall;

pub use book::{too_near, Book, Card, Gone, Kept, LightError, Measurement, Picture, Setup, SCHEMA};
pub use chain::{matrix_for, Lut, LutError, LutInput, Matrix};
pub use frame::{Frame, Screen};
pub use frames::{frames, is_offered, Offered};
pub use look::{Look, Mono, View, WaveMode};
pub use material::{
    device_yaml, merge, read_device, FalseColor, FrameSpec, Holds, Item, LutSpec, Material,
    MaterialError, ScopeTarget, Spec, DEVICE_FOLDER,
};
pub use own_template::TypedBand;
pub use settings::{standard_checks, Check, Settings, CHECKS, SETTINGS_SCHEMA};
pub use templates::{bands, Band, Exposure, Template};
pub use wall::{
    card, is_clipped, is_even, key_state, response, wall, CardFault, Column, KeyState, Response,
    Spot, Wall, KEY_FROM, KEY_TO, TOLERANCE,
};
