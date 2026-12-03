// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! Playing sound at another rate without changing its pitch.
//!
//! Two overlapping grains, each a short stretch of the sound read at its
//! own speed, so its pitch is untouched, and faded in and out with a Hann
//! window. The windows of two grains half a grain apart add to exactly one,
//! so a steady sound stays steady. What the rate changes is only where
//! each new grain starts: the play-head moves at the rate, and every time a
//! grain begins it begins where the head is. Faster than 1x the grains
//! skip over the sound between them, slower they repeat a little of it, and
//! backward each grain still reads forward, so speech is not reversed,
//! only visited back to front. At a rate of 0 both grains read the same
//! stretch round and round, which is how a held frame goes on sounding.
//!
//! Cheap by design: two reads of the mix per output frame and a window, far
//! under what a phase vocoder costs, so it can run inside the audio
//! callback. The sound is read through `mix`, a function from a time on
//! the timeline to one stereo frame, so the player knows nothing of clips.

/// Length of one grain, in seconds. Long enough that speech stays
/// intelligible, short enough to follow a changing rate quickly.
pub const GRAIN_SECONDS: f64 = 0.060;

/// The two-grain player. Create it once per stream; call [`GrainPlayer::reset`]
/// whenever the head jumps (play, seek).
#[derive(Clone, Debug)]
pub struct GrainPlayer {
    length: f64,
    /// Phase of grain A in [0, 1); grain B is half a turn ahead.
    phase: f64,
    start_a: f64,
    start_b: f64,
    primed: bool,
}

impl GrainPlayer {
    /// A player with grains of `length` seconds.
    pub fn new(length: f64) -> Self {
        Self {
            length: length.max(0.005),
            phase: 0.0,
            start_a: 0.0,
            start_b: 0.0,
            primed: false,
        }
    }

    /// Forgets the grains in flight; the next frame starts fresh at the
    /// head. Call after any jump of the head.
    pub fn reset(&mut self) {
        self.primed = false;
    }

    /// One output frame. `head` is where the play-head is now, `step` the
    /// time one output frame covers, `rate` the head's speed as a multiple
    /// of normal (negative backward), and `mix` reads the sound at a time.
    /// The caller moves the head by `step * rate` afterwards.
    pub fn frame<F>(&mut self, head: f64, step: f64, rate: f64, mut mix: F) -> (f32, f32)
    where
        F: FnMut(f64) -> (f32, f32),
    {
        // A grain that begins now should sound the head's place at its own
        // middle, half a grain on, by when the head has moved rate * that.
        let begin = |head: f64, length: f64| head + (rate - 1.0) * length * 0.5;
        if !self.primed {
            self.primed = true;
            self.phase = 0.0;
            // Grain A begins now, at phase 0, silent; grain B is already at
            // its middle, so it must be reading the head's own place there.
            self.start_a = begin(head, self.length);
            self.start_b = head - self.length * 0.5;
        }

        let phase_a = self.phase;
        let phase_b = (phase_a + 0.5).fract();
        let (a_left, a_right) = mix(self.start_a + phase_a * self.length);
        let (b_left, b_right) = mix(self.start_b + phase_b * self.length);
        let weight_a = window(phase_a);
        let weight_b = window(phase_b);
        let out = (
            a_left * weight_a + b_left * weight_b,
            a_right * weight_a + b_right * weight_b,
        );

        // Move on; a grain that wraps begins again at the head.
        let next = phase_a + step / self.length;
        if next >= 1.0 {
            self.phase = next - 1.0;
            self.start_a = begin(head, self.length);
        } else {
            self.phase = next;
            // B wraps when its phase passes 1, half a turn after A.
            if phase_b + step / self.length >= 1.0 {
                self.start_b = begin(head, self.length);
            }
        }
        out
    }
}

/// The Hann window: 0 at the ends of the grain, 1 in the middle.
fn window(phase: f64) -> f32 {
    (0.5 - 0.5 * (std::f64::consts::TAU * phase).cos()) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    /// Runs the player over a mix that is `source`, moving the head the way
    /// the engine does, and returns the left channel.
    fn run<F: FnMut(f64) -> (f32, f32)>(rate: f64, seconds: f64, start: f64, mut source: F) -> Vec<f32> {
        let step = 1.0 / RATE;
        let mut player = GrainPlayer::new(GRAIN_SECONDS);
        let mut head = start;
        let mut out = Vec::new();
        for _ in 0..(seconds * RATE) as usize {
            out.push(player.frame(head, step, rate, &mut source).0);
            head += step * rate;
        }
        out
    }

    /// Frequency by counting upward zero crossings over the middle of the
    /// signal, past the first grains' ramp.
    fn frequency(signal: &[f32]) -> f64 {
        let from = (0.2 * RATE) as usize;
        let body = &signal[from..];
        let crossings = body
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count();
        crossings as f64 / (body.len() as f64 / RATE)
    }

    fn tone(hz: f64) -> impl FnMut(f64) -> (f32, f32) {
        move |t| {
            let value = (std::f64::consts::TAU * hz * t).sin() as f32;
            (value, value)
        }
    }

    #[test]
    fn a_steady_level_stays_steady_at_any_rate() {
        for rate in [1.0, 2.0, 0.5, -2.0, 0.0, 4.0] {
            let out = run(rate, 1.0, 10.0, |_| (1.0, 1.0));
            // Past the first grain, every frame is the full level.
            for (index, value) in out.iter().enumerate().skip((0.2 * RATE) as usize) {
                assert!((value - 1.0).abs() < 1e-3, "rate {rate} frame {index}: {value}");
            }
        }
    }

    #[test]
    fn pitch_is_kept_when_playing_faster() {
        let out = run(2.0, 2.0, 5.0, tone(440.0));
        let hz = frequency(&out);
        assert!((hz - 440.0).abs() < 25.0, "2x: heard {hz} Hz");
    }

    #[test]
    fn pitch_is_kept_when_playing_slower() {
        let out = run(0.5, 2.0, 5.0, tone(440.0));
        let hz = frequency(&out);
        assert!((hz - 440.0).abs() < 25.0, "0.5x: heard {hz} Hz");
    }

    #[test]
    fn pitch_is_kept_backward() {
        let out = run(-1.0, 2.0, 5.0, tone(440.0));
        let hz = frequency(&out);
        assert!((hz - 440.0).abs() < 25.0, "-1x: heard {hz} Hz");
    }

    #[test]
    fn a_held_head_goes_on_sounding() {
        let out = run(0.0, 1.0, 5.0, tone(440.0));
        let loud = out
            .iter()
            .skip((0.2 * RATE) as usize)
            .fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(loud > 0.5, "a held head sounded at {loud}");
        let hz = frequency(&out);
        assert!((hz - 440.0).abs() < 40.0, "held: heard {hz} Hz");
    }

    #[test]
    fn the_sound_heard_is_the_sound_at_the_head() {
        // A ramp equal to the time itself: what comes out is where it was
        // read, so the output, on average, sits on the head.
        let rate = 2.0;
        let start = 10.0;
        let out = run(rate, 1.0, start, |t| (t as f32, t as f32));
        let skip = (0.3 * RATE) as usize;
        let mut worst = 0.0f64;
        for (index, value) in out.iter().enumerate().skip(skip) {
            let head = start + rate * index as f64 / RATE;
            worst = worst.max((f64::from(*value) - head).abs());
        }
        // Within about a grain of the head.
        assert!(worst < GRAIN_SECONDS, "worst distance from the head {worst}");
    }

    #[test]
    fn reset_starts_clean() {
        let mut player = GrainPlayer::new(GRAIN_SECONDS);
        let step = 1.0 / RATE;
        for index in 0..5000 {
            player.frame(1.0 + index as f64 * step, step, 1.0, |_| (1.0, 1.0));
        }
        player.reset();
        let first = player.frame(50.0, step, 1.0, |_| (1.0, 1.0));
        assert!(first.0.is_finite() && first.1.is_finite());
    }
}
