// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! What a baked scratch was made from, kept beside the baked files so the
//! take can be opened again and baked anew: the footage, where in it the
//! hand moved, and how. A plain JSON file; the baked clip itself is an
//! ordinary clip on ordinary files, and the project's own format is not
//! touched (see the Scratch bake plan in docs/TIMELINE_RULES.md).

use concat_core::TimeMap;
use serde::{Deserialize, Serialize};

/// One moment of the take: seconds since Record, the second of the footage
/// the hand had reached (counted from the clip's in-point), and whether a
/// finger was on the pad.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moment {
    pub at: f64,
    pub place: f64,
    pub down: bool,
}

/// The recipe of one baked scratch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    /// The footage the take was made on.
    pub media: String,
    /// The second of the footage the clip started at.
    pub source_start: f64,
    /// Seconds of clip across the pad when it was recorded.
    pub reach: f64,
    /// The sound's grain length, in milliseconds.
    pub grain_ms: u32,
    pub take: Vec<Moment>,
    /// Where the sound comes from when it is not the footage's own: a
    /// separate sound clip laid with a picture that has none.
    #[serde(default)]
    pub sound: Option<SoundSource>,
}

/// A sound file standing in for the footage's own sound.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoundSource {
    /// The file.
    pub media: String,
    /// The second of it that sounds where the picture's clip starts.
    pub source_start: f64,
    /// Seconds of this file for each second of the picture's footage: 1
    /// for a sound laid at the footage's own pace, less where the picture
    /// plays faster than the file, as a mix made on the timeline does.
    #[serde(default = "one")]
    pub pace: f64,
}

fn one() -> f64 {
    1.0
}

impl Recipe {
    /// The hand's place on the clip against time.
    pub fn map(&self) -> Option<TimeMap> {
        TimeMap::new(self.take.iter().map(|m| (m.at, m.place)))
    }

    /// Whether a finger was resting on the pad at `seconds`: as it was at
    /// the last moment at or before then.
    pub fn held(&self, seconds: f64) -> bool {
        let after = self.take.partition_point(|m| m.at <= seconds);
        after > 0 && self.take[after - 1].down
    }

    /// The recipe as the text kept beside the baked files.
    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// A recipe read back; `None` for anything that is not one.
    pub fn from_text(text: &str) -> Option<Recipe> {
        serde_json::from_str(text).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe() -> Recipe {
        Recipe {
            media: "a.mp4".into(),
            source_start: 1.5,
            reach: 2.0,
            grain_ms: 30,
            sound: None,
            take: vec![
                Moment {
                    at: 0.0,
                    place: 0.0,
                    down: true,
                },
                Moment {
                    at: 0.5,
                    place: 1.0,
                    down: false,
                },
            ],
        }
    }

    #[test]
    fn a_recipe_survives_its_text() {
        let one = recipe();
        assert_eq!(Recipe::from_text(&one.to_text()), Some(one));
        assert_eq!(Recipe::from_text("not json"), None);
    }

    #[test]
    fn held_follows_the_last_moment() {
        let one = recipe();
        assert!(one.held(0.2));
        assert!(!one.held(0.6));
        assert!(!one.held(-1.0));
    }
}
