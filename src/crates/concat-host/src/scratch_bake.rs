// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! Baking a scratch take into files: the picture, the sound and the recipe,
//! written beside each other, ready to be imported and placed as an ordinary
//! linked pair (see the Scratch bake plan in docs/TIMELINE_RULES.md). The
//! picture is the engine's own export run over the footage with the take's
//! time map; the sound is the live pad's grains rendered offline
//! ([`crate::scratch_render`]); the recipe is [`crate::scratch_recipe`].

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use concat_core::{Halt, TimeMap};
use concat_export::{ClipKind, ColorSpace, ExportClip, ExportRequest};
use concat_media::{AudioDecoder, AudioOptions, ColorRange, RateMode, SampleFormat, VideoCodec};

use crate::export::Progress;
use crate::scratch_recipe::Recipe;
use crate::scratch_render::{Sound, render};

/// The sound is baked at this rate, whatever the footage's own.
pub const SOUND_RATE: u32 = 48_000;
/// More of the footage than the hand reached is decoded each side, so the
/// grains at the ends of a take have sound to read: seconds.
const MARGIN: f64 = 0.5;

/// Where a bake's files go, named from `stem` inside `folder`: the clip
/// (picture and sound together, a QuickTime file because it holds the
/// sound as it is) and its recipe. The picture and the sound are made
/// apart and joined, and the two parts are removed once they are.
#[derive(Clone, Debug, PartialEq)]
pub struct Files {
    pub video: PathBuf,
    pub recipe: PathBuf,
    picture: PathBuf,
    sound: PathBuf,
}

impl Files {
    pub fn named(folder: &Path, stem: &str) -> Files {
        Files {
            video: folder.join(format!("{stem}.mov")),
            recipe: folder.join(format!("{stem}.scratch.json")),
            picture: folder.join(format!(".{stem}.picture.mp4")),
            sound: folder.join(format!(".{stem}.sound.wav")),
        }
    }
}

/// The first name `scratch N` that has no files yet in `folder`.
pub fn free_stem(folder: &Path) -> String {
    (1..)
        .map(|n| format!("scratch {n}"))
        .find(|stem| {
            let files = Files::named(folder, stem);
            !files.video.exists() && !files.recipe.exists()
        })
        .unwrap_or_else(|| "scratch".into())
}

/// The export that draws the take's picture: the footage over the take's
/// length with its time map, at `size` and the frame rate `rate` (a
/// numerator and denominator), without sound.
pub fn picture_request(
    recipe: &Recipe,
    size: (u32, u32),
    rate: (i64, i64),
    output: &Path,
) -> Result<ExportRequest, String> {
    let map = recipe.map().ok_or("the take has nothing in it")?;
    if map.duration() <= 0.0 {
        return Err("the take has no length".into());
    }
    let mut clip = ExportClip::blank(ClipKind::Video, 0.0, map.duration(), 0);
    clip.path.clone_from(&recipe.media);
    clip.source_start = recipe.source_start;
    // The map is counted from the take's first moment.
    let origin = map.points()[0].0;
    clip.time_map = map.points().iter().map(|&(t, s)| (t - origin, s)).collect();
    clip.muted = true;
    clip.has_audio = Some(false);
    Ok(ExportRequest {
        output: output.to_string_lossy().into_owned(),
        width: size.0,
        height: size.1,
        rate_num: rate.0,
        rate_den: rate.1.max(1),
        crf: 18,
        preset: "medium".into(),
        codec: VideoCodec::default(),
        ten_bit: false,
        rate_mode: RateMode::Vbr,
        bitrate_kbps: 0,
        color_range: ColorRange::Limited,
        color_space: ColorSpace::Sdr,
        hdr: false,
        effect_time_offset: 0.0,
        canvas: [0, 0, 0, 255],
        clips: vec![clip],
        resume: None,
    })
}

/// Draws the picture of a take to `request.output`.
pub fn bake_picture(
    request: &ExportRequest,
    cancel: &AtomicBool,
    progress: impl FnMut(Progress),
) -> Result<String, Halt> {
    crate::export::run(request, cancel, progress)
}

/// The footage's sound from `from` to `to` seconds, as two channels at
/// [`SOUND_RATE`].
fn decode_stereo(path: &str, from: f64, to: f64) -> Result<(Vec<f32>, Vec<f32>), String> {
    let options = AudioOptions {
        start: Some(from),
        duration: Some((to - from).max(0.0)),
        rate: SOUND_RATE,
        channels: 2,
        format: SampleFormat::F32,
        ..AudioOptions::default()
    };
    let mut decoder = AudioDecoder::open(path, &options).map_err(|error| error.to_string())?;
    let all = decoder.collect_f32().map_err(|error| error.to_string())?;
    let (mut left, mut right) = (
        Vec::with_capacity(all.len() / 2),
        Vec::with_capacity(all.len() / 2),
    );
    for pair in all.chunks_exact(2) {
        left.push(pair[0]);
        right.push(pair[1]);
    }
    Ok((left, right))
}

/// The take's sound as two channels at [`SOUND_RATE`]: the footage's own
/// sound read through the live pad's grains along the take.
pub fn sound_of(recipe: &Recipe) -> Result<(Vec<f32>, Vec<f32>), String> {
    let pace = recipe.sound.as_ref().map_or(1.0, |source| source.pace);
    let map = TimeMap::new(recipe.take.iter().map(|m| (m.at, m.place * pace)))
        .ok_or("the take has nothing in it")?;
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for &(_, place) in map.points() {
        low = low.min(place);
        high = high.max(place);
    }
    // In the footage's own seconds, with room for the grains.
    let (path, start) = match &recipe.sound {
        Some(source) => (source.media.as_str(), source.source_start),
        None => (recipe.media.as_str(), recipe.source_start),
    };
    let from = (start + low - MARGIN).max(0.0);
    let to = (start + high + MARGIN).max(from);
    let (left, right) = decode_stereo(path, from, to)?;
    let sound = Sound {
        left: &left,
        right: &right,
        rate: f64::from(SOUND_RATE),
        // The clip's own second zero, in the decoded stretch.
        origin: start - from,
    };
    Ok(render(
        &map,
        &sound,
        f64::from(SOUND_RATE),
        f64::from(recipe.grain_ms) / 1000.0,
        |t| recipe.held(t),
    ))
}

/// Writes two channels as a 16-bit stereo WAV.
pub fn write_wav(path: &Path, left: &[f32], right: &[f32], rate: u32) -> std::io::Result<()> {
    let frames = left.len().min(right.len());
    let data_bytes = (frames * 4) as u32;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_bytes).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?; // PCM
    file.write_all(&2u16.to_le_bytes())?; // stereo
    file.write_all(&rate.to_le_bytes())?;
    file.write_all(&(rate * 4).to_le_bytes())?; // bytes a second
    file.write_all(&4u16.to_le_bytes())?; // bytes a frame
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_bytes.to_le_bytes())?;
    for n in 0..frames {
        for sample in [left[n], right[n]] {
            let value = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            file.write_all(&value.to_le_bytes())?;
        }
    }
    file.flush()
}

/// What a bake made.
#[derive(Clone, Debug, PartialEq)]
pub struct Baked {
    pub files: Files,
    /// Seconds the take lasts.
    pub seconds: f64,
}

/// Bakes `recipe` into `folder` as `stem`: the sound and the recipe first
/// (quick), then the picture (the render, reported through `progress`), then
/// the two joined into one clip.
/// Anything half written is removed if it stops or fails.
pub fn bake(
    recipe: &Recipe,
    folder: &Path,
    stem: &str,
    size: (u32, u32),
    rate: (i64, i64),
    cancel: &AtomicBool,
    progress: impl FnMut(Progress),
) -> Result<Baked, Halt> {
    let files = Files::named(folder, stem);
    let seconds = recipe
        .map()
        .map(|map| map.duration())
        .ok_or_else(|| Halt::Failed("the take has nothing in it".into()))?;
    let parts = |files: &Files| {
        for path in [&files.picture, &files.sound] {
            let _ = std::fs::remove_file(path);
        }
    };
    let undo = |files: &Files| {
        parts(files);
        for path in [&files.video, &files.recipe] {
            let _ = std::fs::remove_file(path);
        }
    };
    std::fs::create_dir_all(folder).map_err(|error| Halt::Failed(error.to_string()))?;
    let result = (|| {
        let (left, right) = sound_of(recipe).map_err(Halt::Failed)?;
        write_wav(&files.sound, &left, &right, SOUND_RATE)
            .map_err(|error| Halt::Failed(error.to_string()))?;
        std::fs::write(&files.recipe, recipe.to_text())
            .map_err(|error| Halt::Failed(error.to_string()))?;
        let request = picture_request(recipe, size, rate, &files.picture).map_err(Halt::Failed)?;
        bake_picture(&request, cancel, progress)?;
        concat_media::audio::mux(&files.picture, &files.sound, &files.video)
            .map_err(|error| Halt::Failed(error.to_string()))?;
        parts(&files);
        Ok(Baked {
            files: files.clone(),
            seconds,
        })
    })();
    if result.is_err() {
        undo(&files);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch_recipe::Moment;

    fn recipe() -> Recipe {
        Recipe {
            media: "a.mp4".into(),
            sound: None,
            source_start: 1.0,
            reach: 2.0,
            grain_ms: 30,
            take: vec![
                Moment {
                    at: 0.0,
                    place: 0.0,
                    down: true,
                },
                Moment {
                    at: 0.5,
                    place: 1.0,
                    down: true,
                },
                Moment {
                    at: 1.0,
                    place: 0.2,
                    down: false,
                },
            ],
        }
    }

    #[test]
    fn the_picture_is_the_footage_over_the_takes_length_with_its_map() {
        let request =
            picture_request(&recipe(), (1920, 1080), (30, 1), Path::new("out.mp4")).unwrap();
        assert_eq!(request.clips.len(), 1);
        let clip = &request.clips[0];
        assert_eq!(clip.path, "a.mp4");
        assert_eq!(clip.duration, 1.0);
        assert_eq!(clip.source_start, 1.0);
        assert_eq!(clip.time_map, vec![(0.0, 0.0), (0.5, 1.0), (1.0, 0.2)]);
        assert_eq!(clip.has_audio, Some(false));
    }

    #[test]
    fn an_empty_take_is_refused() {
        let mut empty = recipe();
        empty.take.clear();
        assert!(picture_request(&empty, (64, 64), (30, 1), Path::new("o.mp4")).is_err());
    }

    #[test]
    fn files_are_named_beside_each_other() {
        let files = Files::named(Path::new("/p/scratch"), "scratch 1");
        assert_eq!(files.video, Path::new("/p/scratch/scratch 1.mov"));
        assert_eq!(files.recipe, Path::new("/p/scratch/scratch 1.scratch.json"));
        assert_ne!(files.picture, files.video);
    }

    #[test]
    fn a_wav_has_the_right_header_and_length() {
        let path = std::env::temp_dir().join("lynxcut-scratch-bake-test.wav");
        write_wav(&path, &[0.0, 0.5, -0.5], &[0.0, 0.25, -0.25], 48_000).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(bytes.len(), 44 + 3 * 4);
        assert_eq!(i16::from_le_bytes([bytes[48], bytes[49]]), 16384);
    }
}
