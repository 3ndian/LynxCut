// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! J, K and L: the shuttle's speeds and what each press does to them.
//!
//! Pure arithmetic, no window and no sound, so the rules can be tested on
//! their own. The transport asks [`Shuttle`] what rate a press leads to and
//! then plays at it; the readout on the monitor is [`Shuttle::label`].
//!
//! The rules follow the editors people already know:
//!
//! - L from rest plays forward at 1x; each further L steps up the ladder,
//!   2x, 4x, 8x, and stays at the top.
//! - J is the same backward.
//! - The opposite key while moving steps the speed down one rung, and from
//!   1x the other way it turns round to 1x in the new direction.
//! - K stops.

/// The speeds, as multiples of normal, one rung per press.
pub const LADDER: [f64; 4] = [1.0, 2.0, 4.0, 8.0];

/// The speed of Shift+J and Shift+L, as a multiple of normal.
pub const SLOW: f64 = 0.5;

/// Where the shuttle is: a signed rate, 0 for stopped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shuttle {
    rate: f64,
}

impl Default for Shuttle {
    fn default() -> Self {
        Self::stopped()
    }
}

impl Shuttle {
    /// At rest.
    pub const fn stopped() -> Self {
        Self { rate: 0.0 }
    }

    /// The signed rate: positive forward, negative backward, 0 at rest.
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// Whether anything is moving.
    pub fn is_moving(&self) -> bool {
        self.rate != 0.0
    }

    /// The rung the speed sits on, 0 for 1x; `None` at rest.
    fn rung(&self) -> Option<usize> {
        let speed = self.rate.abs();
        LADDER.iter().position(|step| (*step - speed).abs() < 1e-9)
    }

    /// L pressed. Returns the new rate.
    pub fn forward(&mut self) -> f64 {
        self.press(1.0)
    }

    /// J pressed. Returns the new rate.
    pub fn reverse(&mut self) -> f64 {
        self.press(-1.0)
    }

    /// Shift+L (`direction` 1) or Shift+J (-1): half speed that way, from
    /// rest or from any speed. A plain press after it goes to 1x, as from
    /// rest. Returns the new rate.
    pub fn slow(&mut self, direction: f64) -> f64 {
        self.rate = direction * SLOW;
        self.rate
    }

    /// K pressed, or the transport paused by other means.
    pub fn stop(&mut self) {
        self.rate = 0.0;
    }

    /// The shared rule: `direction` is +1 for L and -1 for J.
    fn press(&mut self, direction: f64) -> f64 {
        let top = LADDER.len() - 1;
        self.rate = match self.rung() {
            // At rest: 1x the way pressed.
            None => direction * LADDER[0],
            Some(rung) => {
                if self.rate.signum() == direction {
                    // Same way: one rung up, held at the top.
                    direction * LADDER[(rung + 1).min(top)]
                } else if rung == 0 {
                    // The other way at 1x: turn round at 1x.
                    direction * LADDER[0]
                } else {
                    // The other way faster than 1x: one rung down, still
                    // going the way it was.
                    -direction * LADDER[rung - 1]
                }
            }
        };
        self.rate
    }

    /// The monitor's readout: empty at rest and at plain forward 1x, where
    /// there is nothing to say; "2×" or "−4×" otherwise.
    pub fn label(&self) -> String {
        if self.rate == 0.0 || (self.rate - 1.0).abs() < 1e-9 {
            return String::new();
        }
        let sign = if self.rate < 0.0 { "\u{2212}" } else { "" };
        format!("{sign}{}\u{00d7}", self.rate.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_j_and_l_play_at_half_speed() {
        let mut s = Shuttle::stopped();
        assert_eq!(s.slow(1.0), 0.5);
        assert_eq!(s.slow(-1.0), -0.5);
        assert_eq!(s.label(), "\u{2212}0.5\u{00d7}");
        assert_eq!(s.forward(), 1.0, "a plain press goes to 1x");
    }

    #[test]
    fn l_from_rest_plays_forward_at_one() {
        let mut s = Shuttle::stopped();
        assert!(!s.is_moving());
        assert_eq!(s.forward(), 1.0);
        assert!(s.is_moving());
    }

    #[test]
    fn j_from_rest_plays_backward_at_one() {
        let mut s = Shuttle::stopped();
        assert_eq!(s.reverse(), -1.0);
    }

    #[test]
    fn repeated_l_climbs_the_ladder_and_stays_at_the_top() {
        let mut s = Shuttle::stopped();
        let seen: Vec<f64> = (0..6).map(|_| s.forward()).collect();
        assert_eq!(seen, [1.0, 2.0, 4.0, 8.0, 8.0, 8.0]);
    }

    #[test]
    fn repeated_j_climbs_backward() {
        let mut s = Shuttle::stopped();
        let seen: Vec<f64> = (0..5).map(|_| s.reverse()).collect();
        assert_eq!(seen, [-1.0, -2.0, -4.0, -8.0, -8.0]);
    }

    #[test]
    fn the_opposite_key_steps_down_then_turns_round() {
        let mut s = Shuttle::stopped();
        for _ in 0..4 {
            s.forward();
        }
        assert_eq!(s.rate(), 8.0);
        let seen: Vec<f64> = (0..5).map(|_| s.reverse()).collect();
        // 8 -> 4 -> 2 -> 1 -> turn at -1 -> then onward backward.
        assert_eq!(seen, [4.0, 2.0, 1.0, -1.0, -2.0]);
    }

    #[test]
    fn the_opposite_key_from_backward_mirrors() {
        let mut s = Shuttle::stopped();
        s.reverse();
        s.reverse();
        assert_eq!(s.rate(), -2.0);
        assert_eq!(s.forward(), -1.0);
        assert_eq!(s.forward(), 1.0);
    }

    #[test]
    fn k_stops_and_the_next_press_starts_over_at_one() {
        let mut s = Shuttle::stopped();
        s.forward();
        s.forward();
        s.stop();
        assert!(!s.is_moving());
        assert_eq!(s.forward(), 1.0);
    }

    #[test]
    fn the_readout_is_quiet_at_rest_and_at_plain_forward() {
        let mut s = Shuttle::stopped();
        assert_eq!(s.label(), "");
        s.forward();
        assert_eq!(s.label(), "");
        s.forward();
        assert_eq!(s.label(), "2\u{00d7}");
        s.stop();
        s.reverse();
        assert_eq!(s.label(), "\u{2212}1\u{00d7}");
        s.reverse();
        s.reverse();
        assert_eq!(s.label(), "\u{2212}4\u{00d7}");
    }
}
