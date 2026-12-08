// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The volume keys of a clip, as the lanes draw them: dots on the volume
//! line. Option-click on a clip adds one, a drag moves one, a click on one
//! changes how the line arrives at it, Option-click on one takes it off.
//! The keys are the clip's own `sound.volume` keys, the ones the inspector
//! and export read, so nothing here is a second copy.

use super::*;
use concat_doc::model::Ease;

/// A volume key held by the pointer.
pub(super) struct KeyDrag {
    clip: String,
    /// The key the pointer holds, in the clip's order.
    index: usize,
    /// Every key that goes with it - the selected ones, or just it - as
    /// they were at the press: place and gain.
    held: Vec<(usize, Tick, f64)>,
    /// All the clip's keys as they were at the press.
    base: Vec<concat_doc::model::Key<f64>>,
    /// Which of the keys now are the held ones, once they have moved.
    flags: Vec<bool>,
    /// The pointer has moved it; a press that did not is a click.
    moved: bool,
}

/// The eases a dot offers, in the order a click goes through them: the
/// control points of the Bézier a key is approached by.
const EASES: [(f64, f64, f64, f64); 4] = [
    (0.0, 0.0, 1.0, 1.0),
    (0.42, 0.0, 0.58, 1.0),
    (0.42, 0.0, 1.0, 1.0),
    (0.0, 0.0, 0.58, 1.0),
];

/// How many stretches the line is drawn in.
const STEPS: usize = 96;

/// Which of [`EASES`] an ease is, for the dot's look; straight for one
/// that is none of them.
fn ease_index(ease: &Ease) -> i32 {
    let Ease::Bezier { x1, y1, x2, y2 } = *ease else {
        return 0;
    };
    EASES
        .iter()
        .position(|&(a, b, c, d)| {
            (a - x1).abs() < 0.01
                && (b - y1).abs() < 0.01
                && (c - x2).abs() < 0.01
                && (d - y2).abs() < 0.01
        })
        .unwrap_or(0) as i32
}

fn ease_of(index: usize) -> Ease {
    let (x1, y1, x2, y2) = EASES[index % EASES.len()];
    Ease::Bezier { x1, y1, x2, y2 }
}

/// The keys of a clip's volume within its window: each one's place in the
/// key list, how far along the clip it is (0 to 1) and its gain.
fn visible(clip: &Item) -> Vec<(usize, f64, f64)> {
    if doc_view::len_s(clip) <= 0.0 {
        return Vec::new();
    }
    clip.sound
        .volume
        .keys
        .iter()
        .enumerate()
        .filter_map(|(index, key)| {
            let share = doc_view::share_of(clip, key.at);
            (0.0..=1.0)
                .contains(&share)
                .then_some((index, share, key.value.clamp(0.0, 2.0)))
        })
        .collect()
}

/// A clip's volume keys as the lane draws them, and the line through them
/// as path commands in a 1000 by 200 box: empty for a clip with none.
pub(super) fn lane_keys(clip: &Item, picked: &[usize]) -> (ModelRc<VolKeyData>, String) {
    let volume = &clip.sound.volume;
    if volume.keys.is_empty() || doc_view::len_s(clip) <= 0.0 {
        return (ModelRc::default(), String::new());
    }
    let dots: Vec<VolKeyData> = visible(clip)
        .into_iter()
        .map(|(index, share, gain)| VolKeyData {
            at: share as f32,
            gain: gain as f32,
            ease: ease_index(&volume.keys[index].ease),
            selected: picked.contains(&index),
        })
        .collect();
    let mut line = String::new();
    for step in 0..=STEPS {
        let share = step as f64 / STEPS as f64;
        let gain = doc_view::value_at(volume, doc_view::at_share(clip, share)).clamp(0.0, 2.0);
        line.push_str(&format!(
            "{} {:.1} {:.1} ",
            if step == 0 { "M" } else { "L" },
            share * 1000.0,
            (1.0 - gain / 2.0) * 200.0
        ));
    }
    (ModelRc::new(VecModel::from(dots)), line)
}

impl Studio {
    /// What the lanes' volume keys do. `action`: 0 a press, 1 a press with
    /// Option, 5 a press with Shift (adds the key to the picked ones, or
    /// takes it from them), 2 a move, 3 the release, 4 an Option-click on
    /// the clip;
    /// `x` and `y` are how far across the clip and down its sound the
    /// pointer is, 0 to 1, and `tx` and `ty` a few pixels as the same
    /// fractions. Says whether a press took hold of a key.
    pub fn clip_key(&mut self, id: &str, action: i32, x: f32, y: f32, tx: f32, ty: f32) -> bool {
        match action {
            0 | 1 | 5 => return self.key_press(id, action, x, y, tx, ty),
            2 => self.key_move(x, y),
            3 => self.key_release(),
            4 => self.key_add(id, x),
            _ => {}
        }
        false
    }

    fn key_press(&mut self, id: &str, action: i32, x: f32, y: f32, tx: f32, ty: f32) -> bool {
        let Some(clip) = self.clip(id) else {
            return false;
        };
        if self.lane_locked(clip.lane) || tx <= 0.0 || ty <= 0.0 {
            return false;
        }
        let nearest = visible(clip)
            .into_iter()
            .map(|(index, share, gain)| {
                let across = (share as f32 - x) / tx;
                let down = ((1.0 - gain as f32 / 2.0) - y) / ty;
                (index, across * across + down * down)
            })
            .filter(|&(_, far)| far <= 1.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((index, _)) = nearest else {
            // A press that missed every key lets go of the picked ones.
            self.key_picked.clear();
            return false;
        };
        let (Some(item), Some(key)) = (
            doc_view::parse::<ItemId>(id),
            clip.sound.volume.keys.get(index),
        ) else {
            return false;
        };
        let at = key.at;
        self.flush_commit();
        self.transition_selected = None;
        self.media_focused = false;
        self.selection = vec![id.to_owned()];
        if self.key_picked_clip != id {
            self.key_picked.clear();
            self.key_picked_clip = id.to_owned();
        }
        match action {
            // Option: the key is taken off.
            1 => {
                self.key_picked.clear();
                self.apply(Command::ClearClipKey {
                    item,
                    property: KeyProperty::Volume,
                    at,
                });
            }
            // Shift: the key joins the picked ones, or leaves them.
            5 => {
                if let Some(place) = self.key_picked.iter().position(|&held| held == index) {
                    self.key_picked.remove(place);
                } else {
                    self.key_picked.push(index);
                }
            }
            // A press on a picked key takes the picked ones with it; on
            // any other, that key alone is picked.
            _ => {
                if !self.key_picked.contains(&index) {
                    self.key_picked = vec![index];
                }
                let keys = &self
                    .clip(id)
                    .map(|clip| clip.sound.volume.keys.clone())
                    .unwrap_or_default();
                let held = self
                    .key_picked
                    .iter()
                    .filter_map(|&place| keys.get(place).map(|key| (place, key.at, key.value)))
                    .collect();
                self.key_drag = Some(KeyDrag {
                    clip: id.to_owned(),
                    index,
                    held,
                    base: keys.clone(),
                    flags: Vec::new(),
                    moved: false,
                });
            }
        }
        true
    }

    fn key_move(&mut self, x: f32, y: f32) {
        let Some(drag) = self.key_drag.as_ref() else {
            return;
        };
        let (id, index, held) = (drag.clip.clone(), drag.index, drag.held.clone());
        let base = drag.base.clone();
        let Some(anchor) = held.iter().find(|(place, _, _)| *place == index).copied() else {
            return;
        };
        let Some(clip) = self.clip(&id) else {
            return;
        };
        // Where the pointer asks the held key to go, as a move from where
        // it was; unity catches, so the line finds 100% by feel. The time
        // is not held to the clip: a key may go past its ends, and past
        // other keys.
        let share = f64::from(x);
        let asked = clip.offset + TickDur::new((share * clip.len.get() as f64).round() as i64);
        let by_time = asked.get() - anchor.1.get();
        let gain = f64::from(((1.0 - y) * 2.0).clamp(0.0, 2.0));
        let gain = if (gain - 1.0).abs() < 0.04 { 1.0 } else { gain };
        let (mut lowest, mut highest) = (f64::MAX, f64::MIN);
        for &(_, _, value) in &held {
            lowest = lowest.min(value);
            highest = highest.max(value);
        }
        let by_gain = (gain - anchor.2).clamp(-lowest, 2.0 - highest);
        // The keys as they were at the press, the held ones moved, then put
        // in order: a key that crosses another simply lands where it is. A
        // key that stayed and sits within a hair of a moved one makes way.
        let mut keys: Vec<(concat_doc::model::Key<f64>, bool)> = base
            .iter()
            .enumerate()
            .map(
                |(place, key)| match held.iter().find(|(held, _, _)| *held == place) {
                    Some(&(_, at, value)) => (
                        concat_doc::model::Key {
                            at: at + TickDur::new(by_time),
                            value: (value + by_gain).clamp(0.0, 2.0),
                            ease: key.ease.clone(),
                        },
                        true,
                    ),
                    None => (key.clone(), false),
                },
            )
            .collect();
        keys.sort_by_key(|(key, _)| key.at);
        let hair = doc_view::KEY_HAIR.get();
        let landed: Vec<Tick> = keys
            .iter()
            .filter(|(_, moved)| *moved)
            .map(|(key, _)| key.at)
            .collect();
        keys.retain(|(key, moved)| {
            *moved || !landed.iter().any(|at| (*at - key.at).get().abs() <= hair)
        });
        let flags: Vec<bool> = keys.iter().map(|(_, moved)| *moved).collect();
        let places: Vec<usize> = flags
            .iter()
            .enumerate()
            .filter_map(|(place, moved)| moved.then_some(place))
            .collect();
        // The held key's place in the new order: the moved keys keep their
        // order among themselves, so it is the same count along.
        let rank = held.iter().filter(|(place, _, _)| *place < index).count();
        let keys: Vec<concat_doc::model::Key<f64>> = keys.into_iter().map(|(key, _)| key).collect();
        if self.commit_pending && self.commit_targets != [id.as_str()] {
            self.flush_commit();
        }
        self.commit_targets = vec![id.clone()];
        self.begin_echo();
        self.echo_edit(&id, |clip| {
            doc_view::animated_mut(clip, KeyProperty::Volume).keys = keys;
        });
        if let Some(drag) = self.key_drag.as_mut() {
            drag.moved = true;
            drag.flags = flags;
            if let Some(&place) = places.get(rank) {
                drag.index = place;
            }
        }
        self.key_picked = places;
        self.clip_commit();
    }

    fn key_release(&mut self) {
        let Some(drag) = self.key_drag.take() else {
            return;
        };
        if drag.moved {
            // Keys that went past the clip's ends are let go; the ones
            // still inside stay where they landed.
            let cut = self.clip(&drag.clip).and_then(|clip| {
                let keys = &clip.sound.volume.keys;
                let (from, to) = (clip.offset, clip.offset + clip.len);
                let inside: Vec<bool> = keys
                    .iter()
                    .map(|key| key.at >= from && key.at <= to)
                    .collect();
                if inside.len() != drag.flags.len() || inside.iter().all(|keep| *keep) {
                    return None;
                }
                let kept: Vec<concat_doc::model::Key<f64>> = keys
                    .iter()
                    .zip(&inside)
                    .filter(|(_, keep)| **keep)
                    .map(|(key, _)| key.clone())
                    .collect();
                let picked: Vec<usize> = drag
                    .flags
                    .iter()
                    .zip(&inside)
                    .filter(|(_, keep)| **keep)
                    .enumerate()
                    .filter_map(|(place, (moved, _))| moved.then_some(place))
                    .collect();
                Some((kept, picked))
            });
            if let Some((kept, picked)) = cut {
                self.key_picked = picked;
                self.echo_edit(&drag.clip, |clip| {
                    doc_view::animated_mut(clip, KeyProperty::Volume).keys = kept;
                });
                self.clip_commit();
            }
            self.flush_commit();
            return;
        }
        // A click on one key by itself: how the line arrives at it, the
        // next of the eases. The first key is not arrived at.
        if drag.held.len() > 1 {
            return;
        }
        let Some(item) = doc_view::parse::<ItemId>(&drag.clip) else {
            return;
        };
        let Some(key) = self
            .clip(&drag.clip)
            .and_then(|clip| clip.sound.volume.keys.get(drag.index))
            .filter(|_| drag.index > 0)
            .cloned()
        else {
            return;
        };
        let next = ease_index(&key.ease) as usize + 1;
        self.apply(Command::SetClipKey {
            item,
            property: KeyProperty::Volume,
            at: key.at,
            value: key.value,
            ease: ease_of(next),
        });
    }

    /// Option-click on a clip: a key where it was clicked, at what the
    /// line is there, so the sound does not change until the key is moved.
    fn key_add(&mut self, id: &str, x: f32) {
        let Some(clip) = self.clip(id) else {
            return;
        };
        let Some(item) = doc_view::parse::<ItemId>(id) else {
            return;
        };
        if self.lane_locked(clip.lane) || doc_view::len_s(clip) <= 0.0 {
            return;
        }
        self.key_picked.clear();
        let Some(clip) = self.clip(id) else {
            return;
        };
        let at = doc_view::at_share(clip, f64::from(x.clamp(0.0, 1.0)));
        let value = doc_view::value_at(&clip.sound.volume, at);
        let ease = doc_view::ease_before(&clip.sound.volume.keys, at);
        self.apply(Command::SetClipKey {
            item,
            property: KeyProperty::Volume,
            at,
            value,
            ease,
        });
    }
}
