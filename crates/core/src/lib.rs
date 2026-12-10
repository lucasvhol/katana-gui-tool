//! Kanata Studio core. No GUI or OS dependencies, fully unit-testable.

#![forbid(unsafe_code)]
#![warn(clippy::pedantic)]

pub mod edit;
pub mod model;
pub mod render;
pub mod validate;

pub use edit::{apply, EditError, Intent};
pub use model::{Action, KeyName, Layer, Mod, Project};
pub use render::{render, render_action};
pub use validate::{is_known_key, validate, Problem};
