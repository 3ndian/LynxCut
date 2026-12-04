// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! A general time map: for each second of a piece of timeline, the second of
//! the source it shows. A [`crate::SpeedCurve`] can only run forward; a time
//! map can stop, run backward and jump, which is what a hand on a scratch pad
//! does. It is the first step of turning a take into a clip (see the Scratch
//! bake plan in docs/TIMELINE_RULES.md).

/// Source time as a function of time on the clip, in seconds, piecewise
/// straight between its points and held at the first and last.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeMap {
    /// `(t, source)` with `t` rising.
    points: Vec<(f64, f64)>,
}

impl TimeMap {
    /// Tidy the points: any with a value that is not a number is dropped,
    /// they are put in order of `t`, and of two at the same `t` the later
    /// one stays. `None` when nothing is left.
    pub fn new(points: impl IntoIterator<Item = (f64, f64)>) -> Option<TimeMap> {
        let mut kept: Vec<(f64, f64)> = points
            .into_iter()
            .filter(|(t, s)| t.is_finite() && s.is_finite())
            .collect();
        kept.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut tidy: Vec<(f64, f64)> = Vec::with_capacity(kept.len());
        for point in kept {
            match tidy.last_mut() {
                Some(last) if last.0 == point.0 => *last = point,
                _ => tidy.push(point),
            }
        }
        if tidy.is_empty() {
            None
        } else {
            Some(TimeMap { points: tidy })
        }
    }

    /// The points, `(t, source)`.
    pub fn points(&self) -> &[(f64, f64)] {
        &self.points
    }

    /// How long the map runs, in seconds: from its first `t` to its last.
    pub fn duration(&self) -> f64 {
        self.points.last().map_or(0.0, |last| last.0) - self.points[0].0
    }

    /// The source second shown at `t`.
    pub fn source_at(&self, t: f64) -> f64 {
        let points = &self.points;
        let first = points[0];
        let last = points[points.len() - 1];
        if !t.is_finite() || t <= first.0 {
            return first.1;
        }
        if t >= last.0 {
            return last.1;
        }
        // The stretch holding `t`: the first point after it.
        let after = points.partition_point(|point| point.0 <= t);
        let (t0, s0) = points[after - 1];
        let (t1, s1) = points[after];
        s0 + (s1 - s0) * (t - t0) / (t1 - t0)
    }

    /// Source seconds passing per second on the clip at `t`; negative while
    /// running backward, zero while held. Just after `t`, so at a corner it is
    /// the stretch that is starting.
    pub fn rate_at(&self, t: f64) -> f64 {
        let points = &self.points;
        if points.len() < 2 || !t.is_finite() || t >= points[points.len() - 1].0 {
            return 0.0;
        }
        let after = points.partition_point(|point| point.0 <= t);
        let (t0, s0) = points[after.saturating_sub(1)];
        let (t1, s1) = points[after.max(1)];
        if t < points[0].0 {
            0.0
        } else {
            (s1 - s0) / (t1 - t0)
        }
    }

    /// The source second of each frame of the clip at `fps`, the frame `n`
    /// shown at `n / fps` from the first `t`. At least one frame.
    pub fn frames(&self, fps: f64) -> Vec<f64> {
        let start = self.points[0].0;
        let count = ((self.duration() * fps).round() as usize).max(1);
        (0..count)
            .map(|n| self.source_at(start + n as f64 / fps))
            .collect()
    }

    /// The same map with every source second kept inside `0..=length`, as a
    /// clip cannot show footage it does not have.
    pub fn clamped(&self, length: f64) -> TimeMap {
        TimeMap {
            points: self
                .points
                .iter()
                .map(|&(t, s)| (t, s.clamp(0.0, length.max(0.0))))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(points: &[(f64, f64)]) -> TimeMap {
        TimeMap::new(points.iter().copied()).expect("points")
    }

    #[test]
    fn a_map_runs_straight_between_points_and_holds_at_the_ends() {
        let m = map(&[(0.0, 1.0), (2.0, 3.0)]);
        assert_eq!(m.source_at(-1.0), 1.0);
        assert_eq!(m.source_at(1.0), 2.0);
        assert_eq!(m.source_at(5.0), 3.0);
        assert_eq!(m.duration(), 2.0);
    }

    #[test]
    fn it_can_run_backward_and_stop() {
        let m = map(&[(0.0, 4.0), (1.0, 2.0), (2.0, 2.0)]);
        assert_eq!(m.source_at(0.5), 3.0);
        assert_eq!(m.rate_at(0.5), -2.0);
        assert_eq!(m.rate_at(1.5), 0.0);
    }

    #[test]
    fn bad_points_are_dropped_and_repeats_keep_the_later() {
        let m = map(&[(1.0, 0.0), (f64::NAN, 3.0), (0.0, 5.0), (1.0, 7.0)]);
        assert_eq!(m.points(), &[(0.0, 5.0), (1.0, 7.0)]);
        assert!(TimeMap::new([(f64::NAN, 1.0)]).is_none());
    }

    #[test]
    fn frames_follow_the_map_at_the_frame_rate() {
        let m = map(&[(0.0, 0.0), (1.0, 1.0)]);
        assert_eq!(m.frames(4.0), vec![0.0, 0.25, 0.5, 0.75]);
        assert_eq!(map(&[(0.0, 2.0)]).frames(30.0), vec![2.0]);
    }

    #[test]
    fn clamping_keeps_sources_inside_the_footage() {
        let m = map(&[(0.0, -1.0), (1.0, 9.0)]).clamped(5.0);
        assert_eq!(m.points(), &[(0.0, 0.0), (1.0, 5.0)]);
    }
}
