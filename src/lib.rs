//! NicoloBros: an original 2D side-scrolling platformer.
//!
//! The crate is split so the parts that decide what happens can be tested
//! without a window or an audio device:
//!
//! - [`game`]: the simulation. Pure Rust, deterministic, fixed timestep. It
//!   knows nothing about macroquad or Sonomorph.
//! - [`events`]: the contract between the simulation and everything that
//!   reacts to it (sound, visual feedback). The simulation pushes
//!   [`events::GameEvent`]s; the frontend drains them once a frame.
//! - [`mood`]: how the moment feels (pace, streak, danger), read from the
//!   world; the music and the picture both follow it.
//! - [`playtest`]: records what somebody plays, and plays it again.
//! - [`audio`]: every sound in the game, rendered by Sonomorph at build time
//!   and played through its mixer. Never blocks, and plays silent when there
//!   is no device.
//!
//! The macroquad frontend (window, input, drawing) lives in the binary,
//! `src/main.rs` and `src/render/`.

// Only the simulation (`game`) has to do without them.
#![allow(clippy::disallowed_methods)]

pub mod audio;
pub mod events;
pub mod game;
pub mod mood;
pub mod playtest;
