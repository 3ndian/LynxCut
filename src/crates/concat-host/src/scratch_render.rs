// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! A scratch take's sound, rendered offline: the same grains the pad
//! sounds live (see [`crate::grain`]), run over the clip's decoded sound at
//! the take's own time map, so the baked clip sounds as the hand did. Pure:
//! the sound comes in as samples and goes out as samples, and nothing here
//! knows of files, clips or the timeline.

use crate::grain::GrainPlayer;
use concat_core::TimeMap;

/// A rate below this (in multiples of normal) is a stopped hand, as live.
const MIN_RATE: f64 = 0.002;
/// The sound fades over this many seconds when the hand starts or stops,
/// so the take never clicks; as live.
const FADE: f64 = 0.015;

/// Decoded sound read at a time: linear between samples, silence outside.
pub struct Sound<'a> {
    pub left: &'a [f32],
    pub right: &'a [f32],
    /// Samples per second.
    pub rate: f64,
    /// Seconds of the file the clip's own second zero is at.
    pub origin: f64,
}

impl Sound<'_> {
    /// The stereo frame at `seconds` on the clip.
    pub fn at(&self, seconds: f64) -> (f32, f32) {
        let place = (seconds + self.origin) * self.rate;
        if !place.is_finite() || place < 0.0 {
            return (0.0, 0.0);
        }
        let low = place.floor() as usize;
        let fraction = (place - low as f64) as f32;
        let read = |channel: &[f32]| match (channel.get(low), channel.get(low + 1)) {
            (Some(a), Some(b)) => a + (b - a) * fraction,
            (Some(a), None) => *a,
            _ => 0.0,
        };
        (read(self.left), read(self.right))
    }
}

/// The take's sound at `out_rate` samples a second: `map` is the hand's
/// place on the clip against time, `held` says whether a finger was resting
/// on the pad then (a held hand sounds the stretch under it, as live), and
/// `grain` is the grains' length in seconds. Returns the two channels.
pub fn render(
    map: &TimeMap,
    sound: &Sound,
    out_rate: f64,
    grain: f64,
    held: impl Fn(f64) -> bool,
) -> (Vec<f32>, Vec<f32>) {
    let step = 1.0 / out_rate;
    let frames = ((map.duration() * out_rate).round() as usize).max(1);
    let start = map.points()[0].0;
    let ramp = (step / FADE) as f32;
    let mut player = GrainPlayer::new(grain);
    let mut gain = 0.0f32;
    let mut left = Vec::with_capacity(frames);
    let mut right = Vec::with_capacity(frames);
    for n in 0..frames {
        let t = start + n as f64 * step;
        let head = map.source_at(t);
        let rate = map.rate_at(t);
        let on = held(t) || rate.abs() > MIN_RATE;
        let (l, r) = player.frame(head, step, rate, |at| sound.at(at));
        gain = if on {
            (gain + ramp).min(1.0)
        } else {
            (gain - ramp).max(0.0)
        };
        left.push((l * gain).clamp(-1.0, 1.0));
        right.push((r * gain).clamp(-1.0, 1.0));
    }
    (left, right)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 8000.0;

    fn ramp_sound(seconds: f64) -> (Vec<f32>, Vec<f32>) {
        let count = (seconds * RATE) as usize;
        let channel: Vec<f32> = (0..count)
            .map(|i| (i as f32 / count as f32) * 0.5)
            .collect();
        (channel.clone(), channel)
    }

    #[test]
    fn a_hand_at_rest_is_silent_and_a_held_one_sounds() {
        let (l, r) = ramp_sound(2.0);
        let sound = Sound {
            left: &l,
            right: &r,
            rate: RATE,
            origin: 0.0,
        };
        let still = TimeMap::new([(0.0, 1.0), (1.0, 1.0)]).unwrap();
        let (quiet, _) = render(&still, &sound, RATE, 0.03, |_| false);
        assert!(quiet.iter().all(|x| x.abs() < 1e-6));
        let (held, _) = render(&still, &sound, RATE, 0.03, |_| true);
        assert!(held.iter().skip(2000).any(|x| x.abs() > 0.1));
    }

    #[test]
    fn a_moving_hand_sounds_for_as_long_as_the_take() {
        let (l, r) = ramp_sound(2.0);
        let sound = Sound {
            left: &l,
            right: &r,
            rate: RATE,
            origin: 0.0,
        };
        let map = TimeMap::new([(0.0, 0.0), (1.0, 1.0)]).unwrap();
        let (out, other) = render(&map, &sound, RATE, 0.03, |_| false);
        assert_eq!(out.len(), 8000);
        assert_eq!(out, other);
        assert!(out[4000].abs() > 0.05, "the middle sounds");
        assert!(out[0].abs() < 0.01, "it fades in rather than clicking");
    }

    #[test]
    fn sound_outside_the_file_is_silence() {
        let (l, r) = ramp_sound(1.0);
        let sound = Sound {
            left: &l,
            right: &r,
            rate: RATE,
            origin: 0.0,
        };
        assert_eq!(sound.at(-1.0), (0.0, 0.0));
        assert_eq!(sound.at(5.0), (0.0, 0.0));
    }

    #[test]
    fn running_backward_sounds_too() {
        let (l, r) = ramp_sound(2.0);
        let sound = Sound {
            left: &l,
            right: &r,
            rate: RATE,
            origin: 0.0,
        };
        let map = TimeMap::new([(0.0, 1.5), (1.0, 0.5)]).unwrap();
        let (out, _) = render(&map, &sound, RATE, 0.03, |_| false);
        assert!(out[4000].abs() > 0.05);
    }
}
