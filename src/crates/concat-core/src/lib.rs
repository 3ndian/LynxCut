// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! Core vocabulary of the Concat engine.
//!
//! This crate holds the types that every other crate needs to agree on, and
//! nothing else. It has no dependencies and does no IO.
//!
//! - [`time`] - exact rational timestamps. Every time value in Concat is a
//!   [`time::Rational`] number of seconds. Never `f64`.
//! - [`arena`] - generational arenas and `Copy` handles, the way Concat models
//!   graphs.
//! - [`frame`] - a decoded RGBA8 image buffer.
//! - [`halt`] - how work that can be told to stop says whether it was
//!   cancelled or failed.
//! - [`timeline`] - projects, tracks and clips.
//!
//! If you are about to add a dependency to this crate, the thing you are adding
//! probably belongs in `concat-media` or `concat-render` instead.

pub mod animate;
pub mod arena;
pub mod frame;
pub mod halt;
pub mod mask;
pub mod motion;
pub mod retime;
pub mod shader;
#[cfg(test)]
mod speed_curve_tests;
pub mod time;
pub mod timeline;
pub mod timemap;

pub use frame::Frame;
pub use halt::Halt;
pub use retime::SpeedCurve;
pub use shader::{Lut, RevealMap, ShaderPass, Stage, TransitionPass};
pub use time::{FrameRate, Rational, TimeRange};
pub use timeline::{Blend, Clip, ClipId, Project, Timeline, Track, TrackId, TrackKind};
pub use timemap::TimeMap;

/// Whether `LYNXCUT_TRACE` is set: the monitor then writes one line a layer
/// to the terminal, what its effects were planned as and what the device
/// drew, so a frame that comes out wrong can be followed down to the pass.
pub fn trace_frames() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LYNXCUT_TRACE").is_some())
}
