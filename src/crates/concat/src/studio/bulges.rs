// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! A clip's Bulge, Twirl and Stretch Line effects on the monitor: a dot for each,
//! and for the one that is current its outline and grips, and what a drag on
//! a grip does to it.
//!
//! A bulge is an oval on the clip's own picture: a centre and a width and
//! height that are percentages of the picture, a turn on top of the
//! picture's, and a softness. This is that arithmetic run forwards into the
//! output frame, for the outline and the grips, and backwards, for a drag.
//! All in frame pixels, where a turn is a turn; the overlay gets fractions
//! of the frame. The grips are the mask's: the middle moves it, the right
//! edge sets the width, the bottom the height, the corner both, the round
//! handle above turns it, and the one inside the left edge softens it.
//!
//! A Stretch Line has the same grips in fewer places: the middle moves the
//! line (and where along it the stretch is), the right-hand grip is the
//! band's width and the lower one is the stretch's length.
//!
//! Which effect is current is the window's, not the document's (see
//! `Studio::fx_focus`): the one last picked, or else the newest. Escape puts
//! the grips away for a clip (`Studio::fx_hidden`) and leaves a dot for each
//! effect, which brings them back.

use concat_doc::Tick;
use concat_doc::model::{Effect, Entry};

use super::*;

/// The packages the grips belong to.
pub(super) const BULGE: &str = "concat.bulge";
pub(super) const STRETCH: &str = "concat.stretch-line";
/// A twirl has a bulge's numbers and so a bulge's grips.
pub(super) const TWIRL: &str = "concat.twirl";
/// These two have one place each, `x` and `y`, and so one grip: the place.
pub(super) const ZOOM_BLUR: &str = "concat.zoom-blur";
pub(super) const LENS_FLARE: &str = "concat.lens-flare";

/// Whether effects of `package` have grips on the monitor.
pub(super) fn has_grips(package: &str) -> bool {
    package == BULGE || package == STRETCH || package == TWIRL || is_point(package)
}

/// Whether `package` is placed by one point alone.
fn is_point(package: &str) -> bool {
    package == ZOOM_BLUR || package == LENS_FLARE
}

/// Where a point effect sits when it has not been moved: the package's own
/// defaults.
fn point_home(package: &str) -> (f64, f64) {
    if package == LENS_FLARE {
        (72.0, 26.0)
    } else {
        (50.0, 50.0)
    }
}

/// How much of the frame's shorter side a new Bulge or Twirl spans.
const START_SPAN: f64 = 50.0;

/// Gives a new Bulge or Twirl a round shape: its width and height are each
/// a percent of their own side, so they are set so the two come to the same
/// number of pixels, `START_SPAN` percent of the shorter side, whatever the
/// frame's shape. Anything else is left as it is.
pub(super) fn start_round(effect: &mut Effect, (w, h): (u32, u32)) {
    if effect.package != BULGE && effect.package != TWIRL {
        return;
    }
    let (w, h) = (f64::from(w.max(1)), f64::from(h.max(1)));
    let across = START_SPAN * h.min(w);
    doc_view::set_param(effect, "width", (across / w).clamp(2.0, 100.0));
    doc_view::set_param(effect, "height", (across / h).clamp(2.0, 100.0));
}

/// A bulge's numbers at one instant, in the package's own units: percent
/// of the picture, degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulgeAt {
    /// A Bulge's strength in percent; a Twirl has none and keeps the
    /// default, which no drag of its grips changes.
    pub strength: f64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation: f64,
    pub softness: f64,
}

impl BulgeAt {
    /// `effect`'s numbers at `at`, a tick of its item's content time; a
    /// number it does not hold is the package's default.
    pub fn of(effect: &Effect, at: Tick) -> BulgeAt {
        let number = |key: &str, default: f64| doc_view::param_at(effect, key, at, default);
        BulgeAt {
            strength: number("strength", 50.0),
            x: number("x", 50.0),
            y: number("y", 50.0),
            width: number("width", 30.0),
            height: number("height", 30.0),
            rotation: number("rotation", 0.0),
            // The Bulge's own default is a smooth 70; the Twirl's is 50.
            softness: number(
                "softness",
                if effect.package == BULGE { 70.0 } else { 50.0 },
            ),
        }
    }

    /// The numbers a drag can change, by the package's keys.
    pub fn numbers(&self) -> [(&'static str, f64); 7] {
        [
            ("strength", self.strength),
            ("x", self.x),
            ("y", self.y),
            ("width", self.width),
            ("height", self.height),
            ("rotation", self.rotation),
            ("softness", self.softness),
        ]
    }

    /// Every number held to the package's range.
    pub fn tidy(mut self) -> BulgeAt {
        self.strength = self.strength.clamp(-300.0, 500.0);
        self.x = self.x.clamp(0.0, 100.0);
        self.y = self.y.clamp(0.0, 100.0);
        self.width = self.width.clamp(2.0, 100.0);
        self.height = self.height.clamp(2.0, 100.0);
        self.rotation = (self.rotation + 180.0).rem_euclid(360.0) - 180.0;
        self.softness = self.softness.clamp(0.0, 100.0);
        self
    }
}

/// One of the current bulge's grips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulgeGrip {
    Move,
    Width,
    Height,
    Corner,
    Rotate,
    Soft,
    /// The strength's pull arrow.
    Pull,
}

/// How far up the oval's height the arrow can reach, and how fast it gets
/// there: strength 100 is about half way, 300 nearly all of it.
const PULL_REACH: f64 = 0.85;
const PULL_SCALE: f64 = 170.0;

impl BulgeGrip {
    /// The first number the overlay gives a bulge grip; the mask's are
    /// below it.
    pub const FIRST: i32 = 30;
    /// The first number of the dots that stand for the other bulges: dot
    /// `n` is `DOT + n`, `n` counting the clip's bulges in chain order.
    pub const DOT: i32 = 100;

    /// The grip the overlay's number names, if it is one of the six.
    pub fn of(number: i32) -> Option<BulgeGrip> {
        Some(match number - Self::FIRST {
            0 => BulgeGrip::Move,
            1 => BulgeGrip::Width,
            2 => BulgeGrip::Height,
            3 => BulgeGrip::Corner,
            4 => BulgeGrip::Rotate,
            5 => BulgeGrip::Soft,
            6 => BulgeGrip::Pull,
            // The other sides' middles and the other three corners: the
            // same drags as the first of each, from the other side.
            7 => BulgeGrip::Width,
            8 => BulgeGrip::Height,
            9..=11 => BulgeGrip::Corner,
            _ => return None,
        })
    }

    /// Whether the overlay's number is a bulge's, a grip or a dot.
    pub fn owns(number: i32) -> bool {
        number >= Self::DOT || Self::of(number).is_some()
    }
}

/// A bulge placed in the frame: where its picture is and how it is turned,
/// and the bulge's numbers at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulgeFrame {
    pub bulge: BulgeAt,
    /// The picture's place in the frame, in fractions of it.
    pub foot: Footprint,
    /// The output frame, in pixels.
    pub size: (f64, f64),
}

impl BulgeFrame {
    pub fn new(bulge: BulgeAt, foot: Footprint, frame: (u32, u32)) -> BulgeFrame {
        BulgeFrame {
            bulge,
            foot,
            size: (f64::from(frame.0.max(1)), f64::from(frame.1.max(1))),
        }
    }

    /// The picture's size in frame pixels, before its turn.
    fn picture(&self) -> (f64, f64) {
        (
            (self.foot.w * self.size.0).max(1.0),
            (self.foot.h * self.size.1).max(1.0),
        )
    }

    /// The bulge's centre, in frame pixels.
    fn centre(&self) -> (f64, f64) {
        let (width, height) = self.picture();
        let lx = (self.bulge.x / 100.0 - 0.5) * width;
        let ly = (self.bulge.y / 100.0 - 0.5) * height;
        let (sin, cos) = self.foot.rotation.to_radians().sin_cos();
        (
            self.foot.cx * self.size.0 + lx * cos - ly * sin,
            self.foot.cy * self.size.1 + lx * sin + ly * cos,
        )
    }

    /// Whether `at`, in frame pixels, is on or inside the box the grips
    /// draw, turned as it is turned.
    pub fn contains(&self, at: (f64, f64)) -> bool {
        let centre = self.centre();
        let (hx, hy) = self.half();
        let (sin, cos) = self.turn().sin_cos();
        let (dx, dy) = (at.0 - centre.0, at.1 - centre.1);
        let across = dx * cos + dy * sin;
        let down = -dx * sin + dy * cos;
        across.abs() <= hx && down.abs() <= hy
    }

    /// Half its width and height, in frame pixels.
    fn half(&self) -> (f64, f64) {
        let (width, height) = self.picture();
        (
            self.bulge.width / 200.0 * width,
            self.bulge.height / 200.0 * height,
        )
    }

    /// Its turn in the frame, in radians: the picture's and its own.
    fn turn(&self) -> f64 {
        (self.foot.rotation + self.bulge.rotation).to_radians()
    }

    /// The point at `local` in the bulge's own axes, in frame pixels.
    fn point(&self, local: (f64, f64)) -> (f64, f64) {
        let centre = self.centre();
        let (sin, cos) = self.turn().sin_cos();
        (
            centre.0 + local.0 * cos - local.1 * sin,
            centre.1 + local.0 * sin + local.1 * cos,
        )
    }

    fn path_point(&self, at: (f64, f64)) -> String {
        format!(
            "{:.2} {:.2}",
            at.0 / self.size.0 * 1000.0,
            at.1 / self.size.0 * 1000.0
        )
    }

    /// The grips, in frame pixels, in [`BulgeGrip`] order from `Move`.
    pub fn grips(&self) -> [(f64, f64); 6] {
        let (hx, hy) = self.half();
        // The turn handle stands off the top edge by a share of the frame.
        let arm = 0.06 * self.size.1;
        // The softness handle sits where the full strength ends: the
        // further in, the softer. Held off the middle so it never covers it.
        let inner = 1.0 - (self.bulge.softness / 100.0).min(0.85);
        [
            self.centre(),
            self.point((hx, 0.0)),
            self.point((0.0, hy)),
            self.point((hx, hy)),
            self.point((0.0, -hy - arm)),
            self.point((-hx * inner, 0.0)),
        ]
    }

    /// The box's other grips - the left and top middles, then the other
    /// three corners - each with its overlay number, in frame pixels.
    pub fn extras(&self) -> [(i32, (f64, f64)); 5] {
        let (hx, hy) = self.half();
        let first = BulgeGrip::FIRST;
        [
            (first + 7, self.point((-hx, 0.0))),
            (first + 8, self.point((0.0, -hy))),
            (first + 9, self.point((-hx, -hy))),
            (first + 10, self.point((hx, -hy))),
            (first + 11, self.point((-hx, hy))),
        ]
    }

    /// Where the strength's pull arrow ends, in frame pixels: up the
    /// bulge's own axis for a swell, down for a sink, bent so that the
    /// whole range of strengths fits inside the oval.
    pub fn pull(&self) -> (f64, f64) {
        let (_, hy) = self.half();
        self.point((
            0.0,
            -hy * PULL_REACH * (self.bulge.strength / PULL_SCALE).tanh(),
        ))
    }

    /// The arrow's shaft, from the middle to its end, as path commands.
    pub fn pull_line(&self) -> String {
        format!(
            "M {} L {}",
            self.path_point(self.centre()),
            self.path_point(self.pull())
        )
    }

    /// A grip's place, in fractions of the frame.
    pub fn fraction(&self, at: (f64, f64)) -> (f32, f32) {
        ((at.0 / self.size.0) as f32, (at.1 / self.size.1) as f32)
    }

    /// The box and the ring where full strength ends, as path commands in
    /// thousandths of the frame's width, down as well as across, so a turn
    /// stays a turn; the overlay's viewbox is as tall as the frame is.
    pub fn outline(&self) -> String {
        let (hx, hy) = self.half();
        let corners = [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)];
        let mut out = String::new();
        for (index, local) in corners.into_iter().enumerate() {
            let verb = if index == 0 { "M" } else { "L" };
            out.push_str(&format!("{verb} {} ", self.path_point(self.point(local))));
        }
        out.push_str("Z ");
        // The rim, where the effect ends (the oval the box holds), and the
        // ring inside it where full strength ends.
        let inner = 1.0 - (self.bulge.softness / 100.0).min(0.85);
        for (ring, scale) in [1.0, inner].into_iter().enumerate() {
            for index in 0..48 {
                let angle = f64::from(index) / 48.0 * std::f64::consts::TAU;
                let (sin, cos) = angle.sin_cos();
                let verb = if index == 0 { "M" } else { "L" };
                let local = (hx * scale * cos, hy * scale * sin);
                out.push_str(&format!("{verb} {} ", self.path_point(self.point(local))));
            }
            out.push_str(if ring == 0 { "Z " } else { "Z" });
        }
        out
    }

    /// The bulge's numbers with `grip` dragged from `from` to `to`, both in
    /// frame pixels. Only the numbers that grip moves differ.
    pub fn dragged(&self, grip: BulgeGrip, from: (f64, f64), to: (f64, f64)) -> BulgeAt {
        let mut next = self.bulge;
        let (picture_w, picture_h) = self.picture();
        let (hx, hy) = self.half();
        let centre = self.centre();
        let (sin, cos) = self.turn().sin_cos();
        // The pointer in the bulge's own axes.
        let (dx, dy) = (to.0 - centre.0, to.1 - centre.1);
        let along = dx * cos + dy * sin;
        let across = -dx * sin + dy * cos;
        match grip {
            BulgeGrip::Move => {
                // The move is in the frame; the numbers are in the picture,
                // which may be turned.
                let (pin, pcos) = self.foot.rotation.to_radians().sin_cos();
                let (mx, my) = (to.0 - from.0, to.1 - from.1);
                let lx = mx * pcos + my * pin;
                let ly = -mx * pin + my * pcos;
                next.x = self.bulge.x + lx / picture_w * 100.0;
                next.y = self.bulge.y + ly / picture_h * 100.0;
            }
            BulgeGrip::Width => next.width = along.abs() * 2.0 / picture_w * 100.0,
            BulgeGrip::Height => next.height = across.abs() * 2.0 / picture_h * 100.0,
            BulgeGrip::Corner => {
                let share = (along.abs() / hx.max(1e-6) + across.abs() / hy.max(1e-6)) / 2.0;
                next.width = self.bulge.width * share;
                next.height = self.bulge.height * share;
            }
            BulgeGrip::Rotate => {
                // The handle stands on the bulge's own up, a quarter turn
                // behind the direction its own x axis points.
                let angle = dy.atan2(dx).to_degrees() + 90.0;
                next.rotation = angle - self.foot.rotation;
            }
            BulgeGrip::Pull => {
                let reach = (hy * PULL_REACH).max(1e-6);
                let share = (-across / reach).clamp(-0.995, 0.995);
                next.strength = PULL_SCALE * share.atanh();
            }
            BulgeGrip::Soft => {
                // Inside the left edge: at the edge none, at the middle all.
                next.softness = (1.0 - (-along) / hx.max(1e-6)).clamp(0.0, 1.0) * 100.0;
            }
        }
        next.tidy()
    }
}

/// A Stretch Line's numbers at one instant, in the package's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StretchAt {
    /// 0 for a horizontal line, 1 for a vertical one.
    pub axis: f64,
    /// Where the line is across the picture, in percent.
    pub position: f64,
    /// How far the picture is pushed, in percent of the picture.
    pub stretch: f64,
    /// 0 down or right, 1 up or left, 2 both ways.
    pub direction: f64,
    /// How much of the line is stretched, in percent, and where its middle is.
    pub band_width: f64,
    pub band_position: f64,
}

impl StretchAt {
    pub fn of(effect: &Effect, at: Tick) -> StretchAt {
        let number = |key: &str, default: f64| doc_view::param_at(effect, key, at, default);
        StretchAt {
            axis: number("axis", 0.0),
            position: number("position", 50.0),
            stretch: number("stretch", 25.0),
            direction: number("direction", 0.0),
            band_width: number("band_width", 100.0),
            band_position: number("band_position", 50.0),
        }
    }

    /// The numbers a drag can change, by the package's keys.
    pub fn numbers(&self) -> [(&'static str, f64); 4] {
        [
            ("position", self.position),
            ("stretch", self.stretch),
            ("band_width", self.band_width),
            ("band_position", self.band_position),
        ]
    }

    pub fn tidy(mut self) -> StretchAt {
        self.position = self.position.clamp(0.0, 100.0);
        self.stretch = self.stretch.clamp(0.0, 100.0);
        self.band_width = self.band_width.clamp(1.0, 100.0);
        self.band_position = self.band_position.clamp(0.0, 100.0);
        self
    }
}

/// A Stretch Line placed in the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StretchFrame {
    pub stretch: StretchAt,
    pub foot: Footprint,
    pub size: (f64, f64),
}

/// A point `(u, v)` of a picture, in fractions of it, as a point of the
/// frame in pixels.
fn picture_point(foot: &Footprint, size: (f64, f64), uv: (f64, f64)) -> (f64, f64) {
    let lx = (uv.0 - 0.5) * (foot.w * size.0).max(1.0);
    let ly = (uv.1 - 0.5) * (foot.h * size.1).max(1.0);
    let (sin, cos) = foot.rotation.to_radians().sin_cos();
    (
        foot.cx * size.0 + lx * cos - ly * sin,
        foot.cy * size.1 + lx * sin + ly * cos,
    )
}

/// The other way: a point of the frame in pixels as a point of the picture.
fn picture_local(foot: &Footprint, size: (f64, f64), at: (f64, f64)) -> (f64, f64) {
    let dx = at.0 - foot.cx * size.0;
    let dy = at.1 - foot.cy * size.1;
    let (sin, cos) = foot.rotation.to_radians().sin_cos();
    let lx = dx * cos + dy * sin;
    let ly = -dx * sin + dy * cos;
    (
        lx / (foot.w * size.0).max(1.0) + 0.5,
        ly / (foot.h * size.1).max(1.0) + 0.5,
    )
}

impl StretchFrame {
    pub fn new(stretch: StretchAt, foot: Footprint, frame: (u32, u32)) -> StretchFrame {
        StretchFrame {
            stretch,
            foot,
            size: (f64::from(frame.0.max(1)), f64::from(frame.1.max(1))),
        }
    }

    fn vertical(&self) -> bool {
        self.stretch.axis > 0.5
    }

    /// A place by how far along the line and how far across it, in
    /// fractions of the picture, as a point of the picture.
    fn uv(&self, along: f64, across: f64) -> (f64, f64) {
        if self.vertical() {
            (across, along)
        } else {
            (along, across)
        }
    }

    /// A point of the picture as how far along the line and across it.
    fn split(&self, uv: (f64, f64)) -> (f64, f64) {
        if self.vertical() {
            (uv.1, uv.0)
        } else {
            (uv.0, uv.1)
        }
    }

    fn point(&self, along: f64, across: f64) -> (f64, f64) {
        picture_point(&self.foot, self.size, self.uv(along, across))
    }

    /// Which way the picture is pushed, and how far each side gives way.
    fn push(&self) -> (f64, f64) {
        let sign = if self.stretch.direction > 0.5 && self.stretch.direction < 1.5 {
            -1.0
        } else {
            1.0
        };
        let reach = if self.stretch.direction > 1.5 {
            self.stretch.stretch / 200.0
        } else {
            self.stretch.stretch / 100.0
        };
        (sign, reach)
    }

    /// The half of the band's width, in fractions of the line.
    fn half_band(&self) -> f64 {
        if self.stretch.band_width >= 99.5 {
            0.5
        } else {
            self.stretch.band_width / 200.0
        }
    }

    pub fn centre(&self) -> (f64, f64) {
        self.point(
            self.stretch.band_position / 100.0,
            self.stretch.position / 100.0,
        )
    }

    pub fn grips(&self) -> [(f64, f64); 6] {
        let along = self.stretch.band_position / 100.0;
        let across = self.stretch.position / 100.0;
        let (sign, reach) = self.push();
        let middle = self.centre();
        [
            middle,
            self.point((along + self.half_band()).min(1.0), across),
            self.point(along, (across + sign * reach).clamp(0.0, 1.0)),
            middle,
            middle,
            middle,
        ]
    }

    /// The line across the picture and the strip it is stretched over, as
    /// path commands on a thousand-unit box over the frame.
    pub fn outline(&self) -> String {
        let path = |p: (f64, f64)| {
            format!(
                "{:.2} {:.2}",
                p.0 / self.size.0 * 1000.0,
                p.1 / self.size.0 * 1000.0
            )
        };
        let across = self.stretch.position / 100.0;
        let (sign, reach) = self.push();
        let from = (self.stretch.band_position / 100.0 - self.half_band()).max(0.0);
        let to = (self.stretch.band_position / 100.0 + self.half_band()).min(1.0);
        let mut out = format!(
            "M {} L {} ",
            path(self.point(0.0, across)),
            path(self.point(1.0, across))
        );
        let both = self.stretch.direction > 1.5;
        let (near, far) = if both {
            ((across - reach).max(0.0), (across + reach).min(1.0))
        } else {
            (across, (across + sign * reach).clamp(0.0, 1.0))
        };
        out.push_str(&format!(
            "M {} L {} L {} L {} Z",
            path(self.point(from, near)),
            path(self.point(to, near)),
            path(self.point(to, far)),
            path(self.point(from, far))
        ));
        out
    }

    /// Whether `at`, in frame pixels, is on the line or in the strip it is
    /// stretched over. A few pixels beyond either count, so a line that
    /// has no strip - a stretch of nothing - can still be taken hold of,
    /// and the whole length of the line can, not only the band's part.
    pub fn contains(&self, at: (f64, f64)) -> bool {
        const GRAB: f64 = 14.0;
        let (along, across) = self.split(picture_local(&self.foot, self.size, at));
        let (sign, reach) = self.push();
        let line = self.stretch.position / 100.0;
        let (near, far) = if self.stretch.direction > 1.5 {
            (line - reach, line + reach)
        } else {
            (line, line + sign * reach)
        };
        let (low, high) = (near.min(far), near.max(far));
        let from = self.stretch.band_position / 100.0 - self.half_band();
        let to = self.stretch.band_position / 100.0 + self.half_band();
        let (width, height) = (
            (self.foot.w * self.size.0).max(1.0),
            (self.foot.h * self.size.1).max(1.0),
        );
        let (along_px, across_px) = if self.vertical() {
            (height, width)
        } else {
            (width, height)
        };
        let (slack_along, slack_across) = (GRAB / along_px, GRAB / across_px);
        let in_strip = along >= from - slack_along
            && along <= to + slack_along
            && across >= low - slack_across
            && across <= high + slack_across;
        let on_line = (-slack_along..=1.0 + slack_along).contains(&along)
            && (across - line).abs() <= slack_across;
        in_strip || on_line
    }

    pub fn dragged(&self, grip: BulgeGrip, from: (f64, f64), to: (f64, f64)) -> StretchAt {
        let mut next = self.stretch;
        let (along_to, across_to) = self.split(picture_local(&self.foot, self.size, to));
        let (along_from, across_from) = self.split(picture_local(&self.foot, self.size, from));
        let (sign, _) = self.push();
        match grip {
            BulgeGrip::Move => {
                next.position = self.stretch.position + (across_to - across_from) * 100.0;
                next.band_position = self.stretch.band_position + (along_to - along_from) * 100.0;
            }
            BulgeGrip::Width => {
                next.band_width =
                    (along_to - self.stretch.band_position / 100.0).abs() * 2.0 * 100.0;
            }
            BulgeGrip::Height => {
                let share = if self.stretch.direction > 1.5 {
                    0.5
                } else {
                    1.0
                };
                let away = (across_to - self.stretch.position / 100.0) * sign;
                next.stretch = away.max(0.0) / share * 100.0;
            }
            _ => {}
        }
        next.tidy()
    }
}

/// Where a point effect - a zoom blur, a lens flare - sits, in percent of
/// the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointAt {
    pub x: f64,
    pub y: f64,
}

impl PointAt {
    pub fn of(effect: &Effect, at: Tick) -> PointAt {
        let home = point_home(&effect.package);
        let number = |key: &str, default: f64| doc_view::param_at(effect, key, at, default);
        PointAt {
            x: number("x", home.0),
            y: number("y", home.1),
        }
    }

    /// The numbers a drag can change, by the package's keys.
    pub fn numbers(&self) -> [(&'static str, f64); 2] {
        [("x", self.x), ("y", self.y)]
    }

    pub fn tidy(mut self) -> PointAt {
        self.x = self.x.clamp(0.0, 100.0);
        self.y = self.y.clamp(0.0, 100.0);
        self
    }
}

/// A point effect placed in the frame. Its box is a round patch about the
/// point, a share of the frame's shorter side across, and a press anywhere
/// in it takes hold of the point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointFrame {
    pub point: PointAt,
    pub foot: Footprint,
    pub size: (f64, f64),
}

impl PointFrame {
    pub fn new(point: PointAt, foot: Footprint, frame: (u32, u32)) -> PointFrame {
        PointFrame {
            point,
            foot,
            size: (f64::from(frame.0.max(1)), f64::from(frame.1.max(1))),
        }
    }

    /// The patch's radius, in frame pixels.
    fn reach(&self) -> f64 {
        0.07 * self.size.0.min(self.size.1)
    }

    pub fn centre(&self) -> (f64, f64) {
        picture_point(
            &self.foot,
            self.size,
            (self.point.x / 100.0, self.point.y / 100.0),
        )
    }

    pub fn contains(&self, at: (f64, f64)) -> bool {
        let centre = self.centre();
        let (dx, dy) = (at.0 - centre.0, at.1 - centre.1);
        dx * dx + dy * dy <= self.reach() * self.reach()
    }

    /// Every grip is the point: it has the one.
    pub fn grips(&self) -> [(f64, f64); 6] {
        [self.centre(); 6]
    }

    /// The patch as a circle, as path commands on a thousand-unit box over
    /// the frame.
    pub fn outline(&self) -> String {
        let centre = self.centre();
        let scale = 1000.0 / self.size.0;
        let radius = self.reach() * scale;
        let (cx, cy) = (centre.0 * scale, centre.1 * scale);
        format!(
            "M {:.2} {:.2} A {r:.2} {r:.2} 0 1 0 {:.2} {:.2} A {r:.2} {r:.2} 0 1 0 {:.2} {:.2} Z",
            cx - radius,
            cy,
            cx + radius,
            cy,
            cx - radius,
            cy,
            r = radius,
        )
    }

    pub fn dragged(&self, grip: BulgeGrip, from: (f64, f64), to: (f64, f64)) -> PointAt {
        let mut next = self.point;
        if grip == BulgeGrip::Move {
            let (u_to, v_to) = picture_local(&self.foot, self.size, to);
            let (u_from, v_from) = picture_local(&self.foot, self.size, from);
            next.x = self.point.x + (u_to - u_from) * 100.0;
            next.y = self.point.y + (v_to - v_from) * 100.0;
        }
        next.tidy()
    }
}

/// One effect's numbers at an instant, whichever kind it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxAt {
    Bulge(BulgeAt),
    Stretch(StretchAt),
    Point(PointAt),
}

impl FxAt {
    /// The numbers a drag can change, by the package's keys.
    fn numbers(&self) -> Vec<(&'static str, f64)> {
        match self {
            FxAt::Bulge(at) => at.numbers().to_vec(),
            FxAt::Stretch(at) => at.numbers().to_vec(),
            FxAt::Point(at) => at.numbers().to_vec(),
        }
    }
}

/// One effect placed in the frame, whichever kind it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxFrame {
    Bulge(BulgeFrame),
    Stretch(StretchFrame),
    Point(PointFrame),
}

impl FxFrame {
    /// The effect's numbers as the press found them.
    pub fn at(&self) -> FxAt {
        match self {
            FxFrame::Bulge(frame) => FxAt::Bulge(frame.bulge),
            FxFrame::Stretch(frame) => FxAt::Stretch(frame.stretch),
            FxFrame::Point(frame) => FxAt::Point(frame.point),
        }
    }

    /// 0 for a bulge, 1 for a stretch line, 2 for a point: which grips the
    /// overlay draws.
    fn kind(&self) -> i32 {
        match self {
            FxFrame::Bulge(_) => 0,
            FxFrame::Stretch(_) => 1,
            FxFrame::Point(_) => 2,
        }
    }

    fn size(&self) -> (f64, f64) {
        match self {
            FxFrame::Bulge(frame) => frame.size,
            FxFrame::Stretch(frame) => frame.size,
            FxFrame::Point(frame) => frame.size,
        }
    }

    fn centre(&self) -> (f64, f64) {
        match self {
            FxFrame::Bulge(frame) => frame.centre(),
            FxFrame::Stretch(frame) => frame.centre(),
            FxFrame::Point(frame) => frame.centre(),
        }
    }

    fn grips(&self) -> [(f64, f64); 6] {
        match self {
            FxFrame::Bulge(frame) => frame.grips(),
            FxFrame::Stretch(frame) => frame.grips(),
            FxFrame::Point(frame) => frame.grips(),
        }
    }

    fn outline(&self) -> String {
        match self {
            FxFrame::Bulge(frame) => frame.outline(),
            FxFrame::Stretch(frame) => frame.outline(),
            FxFrame::Point(frame) => frame.outline(),
        }
    }

    /// Whether `at`, in frame pixels, is on or inside what the overlay
    /// draws for the effect: the box a press takes hold of.
    pub fn contains(&self, at: (f64, f64)) -> bool {
        match self {
            FxFrame::Bulge(frame) => frame.contains(at),
            FxFrame::Stretch(frame) => frame.contains(at),
            FxFrame::Point(frame) => frame.contains(at),
        }
    }

    /// A place in the frame, in fractions of it.
    fn fraction(&self, at: (f64, f64)) -> (f32, f32) {
        let size = self.size();
        ((at.0 / size.0) as f32, (at.1 / size.1) as f32)
    }

    /// The effect's numbers with `grip` dragged from `from` to `to`, both in
    /// frame pixels; `snap` holds a turn to quarter-steps of 15 degrees.
    pub fn dragged(&self, grip: BulgeGrip, from: (f64, f64), to: (f64, f64), snap: bool) -> FxAt {
        match self {
            FxFrame::Bulge(frame) => {
                let mut next = frame.dragged(grip, from, to);
                if snap && grip == BulgeGrip::Rotate {
                    next.rotation = (next.rotation / 15.0).round() * 15.0;
                }
                FxAt::Bulge(next)
            }
            FxFrame::Stretch(frame) => FxAt::Stretch(frame.dragged(grip, from, to)),
            FxFrame::Point(frame) => FxAt::Point(frame.dragged(grip, from, to)),
        }
    }
}

/// Writes one of a bulge's numbers as a gesture means it: its value while
/// it has no keys, the key at `at` once it rides.
fn write_param(effect: &mut Effect, key: &str, value: f64, at: Tick) {
    if doc_view::param_keyed(effect, key) {
        let ease = doc_view::ease_before(doc_view::param_keys(effect, key), at);
        doc_view::set_param_key(effect, key, at, value, ease);
    } else {
        doc_view::set_param(effect, key, value);
    }
}

/// Puts what a drag changed, from `start` to `next`, on the effect named
/// `id` of `clip`: only the numbers the drag moved, so a keyed one it left
/// alone gains no key.
pub(super) fn write_changes(clip: &mut Item, id: &str, start: &FxAt, next: &FxAt, at: Tick) {
    let Some(effect) = clip
        .effects
        .iter_mut()
        .filter_map(Entry::known_mut)
        .find(|effect| effect.id.to_string() == id)
    else {
        return;
    };
    if std::mem::discriminant(start) != std::mem::discriminant(next) {
        return;
    }
    for ((key, value), (_, was)) in next.numbers().into_iter().zip(start.numbers()) {
        if value != was {
            write_param(effect, key, value, at);
        }
    }
}

impl Studio {
    /// The clip's effects that have grips, in the order they apply.
    fn handled<'a>(&self, clip: &'a Item) -> Vec<&'a Effect> {
        clip.effects
            .iter()
            .filter_map(Entry::known)
            .filter(|effect| has_grips(&effect.package))
            .collect()
    }

    /// The effect the grips are on: the one last picked, or else the newest.
    fn current_handled<'a>(&self, clip: &'a Item) -> Option<&'a Effect> {
        let all = self.handled(clip);
        self.fx_focus
            .as_deref()
            .and_then(|focus| all.iter().copied().find(|e| e.id.to_string() == focus))
            .or_else(|| all.last().copied())
    }

    /// `effect` of `clip` placed in the frame at the playhead.
    fn fx_frame(&self, clip: &Item, effect: &Effect) -> FxFrame {
        let at = doc_view::content_at(clip, doc_view::tick(f64::from(self.playhead)));
        // A layer covers the whole frame; a picture is where it is placed.
        let foot = if self.kind(clip) == Kind::Layer {
            Footprint {
                cx: 0.5,
                cy: 0.5,
                w: 1.0,
                h: 1.0,
                rotation: 0.0,
            }
        } else {
            self.footprint(clip)
        };
        let size = self.output_size();
        if effect.package == STRETCH {
            FxFrame::Stretch(StretchFrame::new(StretchAt::of(effect, at), foot, size))
        } else if is_point(&effect.package) {
            FxFrame::Point(PointFrame::new(PointAt::of(effect, at), foot, size))
        } else {
            FxFrame::Bulge(BulgeFrame::new(BulgeAt::of(effect, at), foot, size))
        }
    }

    /// The clip whose effect a press at `x`, `y` (fractions of the frame)
    /// lands inside: with an effect's grips out on the selected clip, the
    /// whole box they draw - a Bulge's oval, a Stretch Line's line and
    /// strip, a point's patch - is the effect's to move, so a press there
    /// never reaches the picture underneath.
    pub(super) fn fx_inside(&self, x: f32, y: f32) -> Option<String> {
        let id = self.sole_selection()?;
        if !self.handles_open(&id) {
            return None;
        }
        let clip = self.clip(&id)?;
        if self.lane_locked(clip.lane) {
            return None;
        }
        let effect = self.current_handled(clip)?;
        let frame = self.fx_frame(clip, effect);
        let (width, height) = self.output_size();
        frame
            .contains((
                f64::from(x) * f64::from(width),
                f64::from(y) * f64::from(height),
            ))
            .then_some(id)
    }

    /// The clip and effect whose box a press at `x`, `y` (fractions of the
    /// frame) lands inside, whether or not that clip is selected: the
    /// topmost thing under the pointer at the playhead, going down the
    /// stack: a clip's effect box before its own picture, its newest effect
    /// first, and a picture over the point hides whatever is below it, so
    /// a press on that picture is not an effect's (None). A press there selects the clip,
    /// brings the effect's grips out and moves it, so nothing has to be
    /// tapped first. Not while playing, on a locked or hidden lane, or on a
    /// clip whose grips were put away with Escape.
    pub(super) fn effect_under(&self, x: f32, y: f32) -> Option<(String, String)> {
        if self.playing {
            return None;
        }
        let doc = self.doc();
        let playhead = doc_view::tick(f64::from(self.shown_time()));
        let frame = self.output_size();
        let at = (
            f64::from(x) * f64::from(frame.0),
            f64::from(y) * f64::from(frame.1),
        );
        // Top of the stack down: what is hit first is what the press takes.
        // A picture over the point covers any effect below it, as on screen.
        for (id, clip) in doc_view::items(doc).into_iter().rev() {
            let picture = self.kind(clip).is_visual();
            if !(picture || self.kind(clip) == Kind::Layer)
                || self.lane_locked(clip.lane)
                || !doc_view::lane(doc, clip.lane).is_some_and(|lane| lane.visible)
                || clip.start > playhead
                || playhead >= doc_view::end(clip)
            {
                continue;
            }
            let id = id.to_string();
            if self.fx_hidden.as_deref() != Some(id.as_str())
                && let Some(effect) = self
                    .handled(clip)
                    .into_iter()
                    .rev()
                    .find(|effect| self.fx_frame(clip, effect).contains(at))
            {
                return Some((id, effect.id.to_string()));
            }
            if picture
                && self
                    .footprint(clip)
                    .contains(f64::from(x), f64::from(y), frame)
            {
                return None;
            }
        }
        None
    }

    /// Whether clip `id` has an effect's grips out on the preview just now.
    pub(super) fn handles_open(&self, id: &str) -> bool {
        self.handles_shown
            && !self.playing
            && self.fx_hidden.as_deref() != Some(id)
            && self.clip(id).is_some_and(|clip| {
                (self.kind(clip).is_visual() || self.kind(clip) == Kind::Layer)
                    && self.current_handled(clip).is_some()
            })
    }

    /// Fills the overlay's effect fields for clip `id`: a dot for each
    /// effect but the current one, and for that one its outline and grips -
    /// or, with the grips put away, a dot for every one.
    pub(super) fn effect_fields(&self, id: &str, clip: &Item, item: &mut StageItemData) {
        if !self.kind(clip).is_visual() && self.kind(clip) != Kind::Layer {
            return;
        }
        if !self.handles_shown || self.playing {
            return;
        }
        let all = self.handled(clip);
        let Some(current) = self.current_handled(clip) else {
            return;
        };
        let open = self.fx_hidden.as_deref() != Some(id);
        item.fx = true;
        item.fx_open = open;
        if open {
            let frame = self.fx_frame(clip, current);
            let grips = frame.grips().map(|grip| frame.fraction(grip));
            item.fx_kind = frame.kind();
            item.fx_path = frame.outline().into();
            // A Bulge, and no other effect with these grips, has a strength.
            if current.package == BULGE
                && let FxFrame::Bulge(bulge) = &frame
            {
                item.fx_pull = true;
                (item.fx_pux, item.fx_puy) = frame.fraction(bulge.pull());
                item.fx_path = format!("{} {}", frame.outline(), bulge.pull_line()).into();
            }
            (item.fx_cx, item.fx_cy) = grips[0];
            (item.fx_wx, item.fx_wy) = grips[1];
            (item.fx_hx, item.fx_hy) = grips[2];
            (item.fx_kx, item.fx_ky) = grips[3];
            (item.fx_rx, item.fx_ry) = grips[4];
            (item.fx_sx, item.fx_sy) = grips[5];
            if let FxFrame::Bulge(bulge) = &frame {
                let at = |n: usize| {
                    let (number, at) = bulge.extras()[n];
                    let (x, y) = frame.fraction(at);
                    FxDotData {
                        x,
                        y,
                        index: number,
                    }
                };
                item.fx_m0 = at(0);
                item.fx_m1 = at(1);
                item.fx_m2 = at(2);
                item.fx_m3 = at(3);
                item.fx_m4 = at(4);
            }
        }
        let dots: Vec<FxDotData> = all
            .iter()
            .enumerate()
            .filter(|(_, effect)| !open || effect.id != current.id)
            .map(|(index, effect)| {
                let other = self.fx_frame(clip, effect);
                let (x, y) = other.fraction(other.centre());
                FxDotData {
                    x,
                    y,
                    index: index as i32,
                }
            })
            .collect();
        item.fx_dots = slint::ModelRc::new(slint::VecModel::from(dots));
    }

    /// A press on one of an effect's grips or dots: that effect becomes the
    /// current one, its grips come back out and a drag of it is armed. The
    /// press is in fractions of the frame.
    pub(super) fn bulge_grip_pressed(
        &mut self,
        clip: &Item,
        id: &str,
        number: i32,
        x: f32,
        y: f32,
    ) {
        let all = self.handled(clip);
        let (effect, grip) = if number >= BulgeGrip::DOT {
            // A dot picks its effect and moves it.
            (
                all.get((number - BulgeGrip::DOT) as usize).copied(),
                Some(BulgeGrip::Move),
            )
        } else {
            (self.current_handled(clip), BulgeGrip::of(number))
        };
        let (Some(effect), Some(grip)) = (effect, grip) else {
            return;
        };
        let frame = self.fx_frame(clip, effect);
        let effect = effect.id.to_string();
        let (width, height) = self.output_size();
        // Handling an effect shows its sliders: the inspector goes to the
        // Effects tab.
        self.inspector_jump = (self.inspector_jump.0 + 1, "Layer", "Effects");
        self.wants_inspector = true;
        self.fx_focus = Some(effect.clone());
        self.fx_hidden = None;
        self.handles_shown = true;
        self.flush_commit();
        self.begin_echo();
        self.gesture = Gesture::StageEffect {
            clip: id.to_owned(),
            effect,
            grip,
            frame,
            from: (
                f64::from(x) * f64::from(width),
                f64::from(y) * f64::from(height),
            ),
        };
    }

    /// The effects panel's row `index` was picked: if it is one with grips,
    /// they go to it and come out.
    pub fn chain_picked(&mut self, audio: bool, index: i32) {
        if audio {
            return;
        }
        let Some(id) = self.sole_selection() else {
            return;
        };
        let Some(clip) = self.clip(&id) else {
            return;
        };
        let picked = usize::try_from(index).ok().and_then(|at| {
            doc_view::chain(&clip.effects)
                .get(at)
                .map(|e| (e.package.clone(), e.id.to_string()))
        });
        if let Some((package, effect)) = picked
            && has_grips(&package)
        {
            self.fx_focus = Some(effect);
            self.fx_hidden = None;
            self.handles_shown = true;
        }
    }

    /// Escape: puts the selected clip's effect grips away. True when there
    /// were some to put away.
    pub fn hide_fx_handles(&mut self) -> bool {
        let Some(id) = self.sole_selection() else {
            return false;
        };
        let Some(clip) = self.clip(&id) else {
            return false;
        };
        if self.handled(clip).is_empty() || self.fx_hidden.as_deref() == Some(id.as_str()) {
            return false;
        }
        self.fx_hidden = Some(id);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(bulge: BulgeAt) -> BulgeFrame {
        // A picture that fills a 1000 by 500 frame, unturned.
        BulgeFrame::new(
            bulge,
            Footprint {
                cx: 0.5,
                cy: 0.5,
                w: 1.0,
                h: 1.0,
                rotation: 0.0,
            },
            (1000, 500),
        )
    }

    fn bulge() -> BulgeAt {
        BulgeAt {
            x: 50.0,
            y: 50.0,
            width: 20.0,
            height: 40.0,
            rotation: 0.0,
            softness: 50.0,
            strength: 50.0,
        }
    }

    #[test]
    fn the_pull_arrow_runs_up_for_a_swell_and_down_for_a_sink() {
        let at_fifty = frame(bulge());
        let tip = at_fifty.pull();
        assert!((tip.0 - 500.0).abs() < 1e-6);
        assert!(tip.1 < 250.0, "up from the middle: {tip:?}");
        let sunk = frame(BulgeAt {
            strength: -50.0,
            ..bulge()
        })
        .pull();
        assert!(sunk.1 > 250.0, "down from the middle: {sunk:?}");
    }

    #[test]
    fn dragging_the_pull_arrow_gives_back_the_strength_it_shows() {
        let at_fifty = frame(bulge());
        let tip = at_fifty.pull();
        let same = at_fifty.dragged(BulgeGrip::Pull, tip, tip);
        assert!((same.strength - 50.0).abs() < 1e-6, "{}", same.strength);
        let far = at_fifty.dragged(BulgeGrip::Pull, tip, (500.0, -400.0));
        assert!(
            far.strength > 400.0 && far.strength <= 500.0,
            "{}",
            far.strength
        );
        let sink = at_fifty.dragged(BulgeGrip::Pull, tip, (500.0, 400.0));
        assert!(
            sink.strength < -250.0 && sink.strength >= -300.0,
            "{}",
            sink.strength
        );
    }

    #[test]
    fn the_grips_sit_where_the_bulge_is() {
        let frame = frame(bulge());
        let grips = frame.grips();
        // The middle of a 1000 by 500 frame.
        assert_eq!(grips[0], (500.0, 250.0));
        // Half the width is 100 px, half the height 100 px.
        assert_eq!(grips[1], (600.0, 250.0));
        assert_eq!(grips[2], (500.0, 350.0));
        assert_eq!(grips[3], (600.0, 350.0));
    }

    #[test]
    fn moving_the_middle_moves_the_numbers_by_the_picture_share() {
        let frame = frame(bulge());
        let next = frame.dragged(BulgeGrip::Move, (500.0, 250.0), (600.0, 300.0));
        assert!((next.x - 60.0).abs() < 1e-9);
        assert!((next.y - 60.0).abs() < 1e-9);
        assert_eq!(next.width, 20.0);
    }

    #[test]
    fn a_side_grip_changes_one_size_and_the_corner_both() {
        let frame = frame(bulge());
        let wider = frame.dragged(BulgeGrip::Width, (600.0, 250.0), (700.0, 250.0));
        assert!((wider.width - 40.0).abs() < 1e-9);
        assert_eq!(wider.height, 40.0);
        let both = frame.dragged(BulgeGrip::Corner, (600.0, 350.0), (700.0, 450.0));
        assert!((both.width - 40.0).abs() < 1e-9);
        assert!((both.height - 80.0).abs() < 1e-9);
    }

    #[test]
    fn the_softness_grip_runs_from_the_left_edge_to_the_middle() {
        let frame = frame(bulge());
        let at_edge = frame.dragged(BulgeGrip::Soft, (450.0, 250.0), (400.0, 250.0));
        assert_eq!(at_edge.softness, 0.0);
        let at_middle = frame.dragged(BulgeGrip::Soft, (450.0, 250.0), (500.0, 250.0));
        assert_eq!(at_middle.softness, 100.0);
    }

    #[test]
    fn the_turn_handle_straight_above_is_no_turn() {
        let frame = frame(bulge());
        let next = frame.dragged(BulgeGrip::Rotate, (500.0, 150.0), (500.0, 100.0));
        assert!(next.rotation.abs() < 1e-9);
        let right = frame.dragged(BulgeGrip::Rotate, (500.0, 150.0), (700.0, 250.0));
        assert!((right.rotation - 90.0).abs() < 1e-9);
    }

    fn line() -> StretchFrame {
        StretchFrame::new(
            StretchAt {
                axis: 0.0,
                position: 50.0,
                stretch: 25.0,
                direction: 0.0,
                band_width: 100.0,
                band_position: 50.0,
            },
            Footprint {
                cx: 0.5,
                cy: 0.5,
                w: 1.0,
                h: 1.0,
                rotation: 0.0,
            },
            (1000, 500),
        )
    }

    #[test]
    fn a_stretch_lines_grips_sit_on_the_line_the_band_and_the_far_edge() {
        let grips = line().grips();
        assert_eq!(grips[0], (500.0, 250.0));
        assert_eq!(grips[1], (1000.0, 250.0));
        assert_eq!(grips[2], (500.0, 375.0));
    }

    #[test]
    fn a_stretch_lines_grips_move_its_numbers() {
        let frame = line();
        let moved = frame.dragged(BulgeGrip::Move, (500.0, 250.0), (600.0, 300.0));
        assert!((moved.position - 60.0).abs() < 1e-9);
        assert!((moved.band_position - 60.0).abs() < 1e-9);
        let longer = frame.dragged(BulgeGrip::Height, (500.0, 375.0), (500.0, 400.0));
        assert!((longer.stretch - 30.0).abs() < 1e-9);
        let narrower = frame.dragged(BulgeGrip::Width, (1000.0, 250.0), (750.0, 250.0));
        assert!((narrower.band_width - 50.0).abs() < 1e-9);
    }
}
