//! Runs kanata in the background and keeps a live link to it.
//!
//! The app never handles keyboard input itself: kanata stays the engine in its
//! own process. This crate starts, stops and restarts it (hidden, no console
//! window), and follows its TCP server for the active layer and reloads.

// Unsafe is denied everywhere except `orphan`, which needs two OS calls.
#![deny(unsafe_code)]
#![warn(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]

mod orphan;
mod process;
mod supervisor;
pub mod systemd;
mod tcp;
mod types;

pub use process::{find_kanata, kanata_version};
pub use supervisor::{Options, Supervisor};
pub use types::{
    LaunchSpec, LogLine, LogStream, RunnerError, RunnerEvent, RunnerMode, RunnerState, RunnerStatus,
};
