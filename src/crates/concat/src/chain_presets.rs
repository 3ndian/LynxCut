// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Effect-chain presets: a clip's chain of picture effects, or of sound
//! filters, kept under a name. Data, never code: a folder of TOML files
//! beside the app's settings, `chain-presets/<id>/preset.toml`, which is
//! how one is shared - send the folder, drop it into the same place.
//!
//! ```toml
//! id = "user.soft-glow-1700000000"
//! name = "Soft glow"
//! audio = false                  # a sound chain when true
//!
//! [[effect]]
//! package = "concat.blur"        # which effect, by its package id
//! enabled = true
//! [effect.params]
//! radius = 0.4                   # the knobs that were set
//! ```
//!
//! Only each knob's own value is kept; its keyframes are specific to one
//! clip's time and travel with motion presets instead. A preset naming an
//! effect this build does not have is applied without that effect.

use std::collections::BTreeMap;
use std::path::PathBuf;

use concat_doc::model::Effect;
use concat_host::AppDirs;
use serde::{Deserialize, Serialize};

/// What the library lists these under, and the prefix of their ids there.
pub const SHELF: &str = "My presets";
pub const PREFIX: &str = "preset:";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub package: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChainPreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub audio: bool,
    #[serde(default, rename = "effect")]
    pub effects: Vec<Link>,
}

pub fn dir(dirs: &AppDirs) -> PathBuf {
    dirs.config.join("chain-presets")
}

/// The links of a chain as a preset keeps them.
pub fn links_of(chain: &[Effect]) -> Vec<Link> {
    chain
        .iter()
        .map(|effect| Link {
            package: effect.package.clone(),
            enabled: effect.enabled,
            params: effect
                .params
                .iter()
                .filter_map(|(key, param)| param.value.map(|value| (key.clone(), value)))
                .collect(),
        })
        .collect()
}

/// Writes a chain as a new preset and says its id.
pub fn save(dirs: &AppDirs, name: &str, audio: bool, chain: &[Effect]) -> Option<String> {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let id = format!("user.{}-{stamp}", slug.trim_matches('-'));
    let preset = ChainPreset {
        id: id.clone(),
        name: name.to_owned(),
        audio,
        effects: links_of(chain),
    };
    let folder = dir(dirs).join(&id);
    std::fs::create_dir_all(&folder).ok()?;
    let text = toml::to_string_pretty(&preset).ok()?;
    std::fs::write(folder.join("preset.toml"), text).ok()?;
    Some(id)
}

/// Every preset in the user's folder, by name. A file that does not parse
/// is skipped: one broken preset should not empty the shelf.
pub fn user(dirs: &AppDirs) -> Vec<ChainPreset> {
    let Ok(entries) = std::fs::read_dir(dir(dirs)) else {
        return Vec::new();
    };
    let mut found: Vec<ChainPreset> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|path| {
            let file = if path.is_dir() {
                path.join("preset.toml")
            } else if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                path
            } else {
                return None;
            };
            let text = std::fs::read_to_string(file).ok()?;
            toml::from_str::<ChainPreset>(&text).ok()
        })
        .filter(|preset| !preset.id.trim().is_empty() && !preset.effects.is_empty())
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_reads_back() {
        let root = std::env::temp_dir().join(format!("lynxcut-chain-test-{}", std::process::id()));
        let dirs = AppDirs {
            config: root.join("config"),
            data: root.join("data"),
        };
        let mut effect = crate::doc_view::new_effect("concat.blur");
        effect.params.insert(
            "radius".into(),
            concat_doc::model::Animated::fixed(Some(0.4)),
        );
        let id = save(&dirs, "Soft", false, &[effect]).expect("saves");
        let found = user(&dirs);
        let preset = found.iter().find(|p| p.id == id).expect("listed");
        assert_eq!(preset.effects[0].package, "concat.blur");
        assert_eq!(preset.effects[0].params.get("radius"), Some(&0.4));
        let _ = std::fs::remove_dir_all(&root);
    }
}
