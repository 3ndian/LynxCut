// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The Scratch tab: a video clip's picture and sound played by hand on a
//! pad, and what the hand did kept as a path (see the Scratch rules in
//! docs/TIMELINE_RULES.md). This is the first step: the pad, the cue strip,
//! Record, Stop, Clear and Play, with the sound heard as the hand moves.
//! Turning a take into a clip on the timeline is the next.

use super::*;
use std::fmt::Write;
use std::time::{Duration, Instant};

/// How much of the clip one full width of the pad moves, to begin with.
const DEFAULT_REACH: f64 = 2.0;
/// The reach the slider offers, in seconds of clip across the pad.
pub const REACH_RANGE: (f64, f64) = (0.25, 20.0);

/// One moment of a take: when, where on the timeline, and whether a finger
/// was on the pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Seconds since Record.
    pub at: f64,
    /// The timeline position the hand had reached, in seconds.
    pub position: f64,
    /// Kept for the bake, which needs to know a hold from a move.
    pub down: bool,
}

/// The Scratch tab's state: what Record has kept and where the hand is.
pub struct ScratchState {
    /// Seconds of clip across the pad.
    pub reach: f64,
    pub recording: bool,
    /// A finger is on the pad.
    pub down: bool,
    pub began: Option<Instant>,
    pub take: Vec<Sample>,
    /// The clip the take belongs to, by id.
    pub clip: Option<String>,
    /// The hand's last move: when and where, for the speed of the next.
    last: Option<(Instant, f64)>,
    rate: f64,
    /// The take being played back: when it began.
    replay: Option<Instant>,
    replay_last: f64,
    timer: slint::Timer,
    /// Keeps the sound going while a finger rests on the pad.
    hold_timer: slint::Timer,
    /// Only the scratched clip's sound is in the engine.
    solo: bool,
    /// A bake is being made.
    pub baking: bool,
    /// The sound is everything that is heard under the clip, mixed, and not
    /// the clip's own or the one audio clip under it.
    pub mix_all: bool,
    /// The mix last made: what it was made from, and the timeline second its
    /// file begins at.
    mix: Option<(String, f64)>,
}

impl Default for ScratchState {
    fn default() -> Self {
        ScratchState {
            reach: DEFAULT_REACH,
            recording: false,
            down: false,
            began: None,
            take: Vec::new(),
            clip: None,
            last: None,
            rate: 0.0,
            replay: None,
            replay_last: 0.0,
            timer: slint::Timer::default(),
            hold_timer: slint::Timer::default(),
            solo: false,
            baking: false,
            mix_all: false,
            mix: None,
        }
    }
}

impl ScratchState {
    /// The take as a time map for the bake: seconds since Record against the
    /// second of the clip the hand had reached, `origin` being where the clip
    /// starts on the timeline. `None` for an empty take.
    #[allow(dead_code)]
    pub fn time_map(&self, origin: f64) -> Option<concat_core::TimeMap> {
        concat_core::TimeMap::new(self.take.iter().map(|s| (s.at, s.position - origin)))
    }
}

impl Studio {
    /// The clip the tab works on - the one selected video clip - with where
    /// it starts and how long it lasts, in timeline seconds.
    fn scratch_target(&self) -> Option<(String, f64, f64)> {
        let id = self.sole_selection()?;
        let clip = self.clip(&id)?;
        matches!(self.kind(clip), Kind::Video)
            .then(|| (id, doc_view::start_s(clip), doc_view::len_s(clip)))
    }

    /// A separate sound to scratch with, when the selected picture has none
    /// of its own: the audio clip that lies over most of it. The second of
    /// that file which sounds where the picture's clip starts goes with it.
    /// `None` when the picture has sound of its own, or nothing lies under it.
    fn scratch_sound_source(
        &self,
        picture: &concat_export::ExportClip,
    ) -> Option<(concat_export::ExportClip, f64)> {
        if picture.has_audio != Some(false) {
            return None;
        }
        let end = picture.start + picture.duration;
        let session = self.session.as_ref()?;
        let best = session
            .flattened_clips()
            .into_iter()
            .filter(|clip| clip.kind == concat_export::ClipKind::Audio && !clip.muted)
            .map(|clip| {
                let over = end.min(clip.start + clip.duration) - picture.start.max(clip.start);
                (over, clip)
            })
            .filter(|(over, _)| *over > 0.05)
            .max_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let source_start = best.source_start + (picture.start - best.start) * best.speed;
        Some((best, source_start))
    }

    /// The picture clip at a place, as the renderer has it.
    fn scratch_picture(&self, start: f64, len: f64) -> Option<concat_export::ExportClip> {
        self.session
            .as_ref()?
            .flattened_clips()
            .into_iter()
            .find(|clip| {
                clip.kind == concat_export::ClipKind::Video
                    && (clip.start - start).abs() < 1e-3
                    && (clip.duration - len).abs() < 1e-3
            })
    }

    /// Everything that is heard under the picture's clip, mixed to one file
    /// in the project's `scratch` folder, as a clip that lays it where it
    /// sounds on the timeline. The file is kept while nothing it was made
    /// of changes. `None` when nothing is heard there, or the mix failed.
    fn scratch_mix(
        &mut self,
        picture: &concat_export::ExportClip,
    ) -> Option<concat_export::ExportClip> {
        use concat_export::ClipKind;
        let (heard, folder) = {
            let session = self.session.as_ref()?;
            let end = picture.start + picture.duration;
            let heard: Vec<concat_export::ExportClip> = session
                .flattened_clips()
                .into_iter()
                .filter(|clip| {
                    !clip.muted && clip.start < end && clip.start + clip.duration > picture.start
                })
                .filter(|clip| {
                    clip.kind == ClipKind::Audio
                        || (clip.kind == ClipKind::Video && clip.has_audio != Some(false))
                })
                .collect();
            (heard, std::path::Path::new(session.path()).join("scratch"))
        };
        if heard.is_empty() {
            return None;
        }
        let end = picture.start + picture.duration;
        let origin = heard
            .iter()
            .map(|clip| clip.start)
            .fold(picture.start, f64::min)
            .max(0.0);
        let mut made = format!("{origin}|{end}");
        for clip in &heard {
            let _ = write!(
                made,
                ";{}|{}|{}|{}|{}|{}|{}|{}|{}|{:?}|{:?}",
                clip.path,
                clip.start,
                clip.duration,
                clip.source_start,
                clip.speed,
                clip.volume,
                clip.fade_in,
                clip.fade_out,
                clip.filter_chain,
                clip.speed_curve,
                clip.audio_stream,
            );
        }
        let file = folder.join(".mix.wav");
        let current = self
            .scratch
            .mix
            .as_ref()
            .is_some_and(|(held, _)| *held == made)
            && file.exists();
        if !current {
            let pieces: Vec<concat_media::audio::AudioClip> = heard
                .iter()
                .flat_map(|clip| {
                    let mut clip = clip.clone();
                    clip.start -= origin;
                    concat_export::audio_pieces(&clip)
                })
                .collect();
            let written = std::fs::create_dir_all(&folder)
                .map_err(|error| error.to_string())
                .and_then(|()| {
                    concat_media::audio::mix_to_file(&pieces, end - origin, &file)
                        .map_err(|error| error.to_string())
                });
            if let Err(error) = written {
                self.scratch.mix = None;
                self.notify(&tf("scratch.mixFailed", &[&error]), true);
                return None;
            }
            self.scratch.mix = Some((made, origin));
        }
        let mut clip = concat_export::ExportClip::blank(ClipKind::Audio, origin, end - origin, 0);
        clip.path = file.to_string_lossy().into_owned();
        clip.has_audio = Some(true);
        Some(clip)
    }

    /// Everything-I-hear on or off. The sound is chosen again at the next
    /// touch of the pad.
    pub fn scratch_set_mix_all(&mut self, on: bool) {
        if self.scratch.mix_all == on {
            return;
        }
        self.scratch.mix_all = on;
        if self.scratch.solo {
            self.scratch.solo = false;
            self.sync_audio();
        }
    }

    /// Whether the take on show is the selected clip's own: a take belongs
    /// to the clip it was made on, and another clip chosen shows none.
    fn scratch_mine(&self) -> bool {
        self.scratch.clip.is_some() && self.scratch.clip == self.scratch_target().map(|(id, ..)| id)
    }

    /// The sound of the hand going from `from` to `to`: its speed, smoothed
    /// with the last move's, so the sound follows it. Always heard here,
    /// whatever the timeline's own scrub setting says.
    fn scratch_sound(&mut self, from: f64, to: f64, hold: bool) {
        self.host.playback.set_scrub_grain(self.prefs.scrub_grain());
        let now = Instant::now();
        let raw = match self.scratch.last.replace((now, to)) {
            Some((last, _)) => {
                let gap = now.duration_since(last).as_secs_f64();
                if gap > 0.0005 && gap < 0.25 {
                    (to - from) / gap
                } else {
                    self.scratch.rate = 0.0;
                    0.0
                }
            }
            None => {
                self.scratch.rate = 0.0;
                0.0
            }
        };
        let rate = (0.5 * self.scratch.rate + 0.5 * raw).clamp(-24.0, 24.0);
        self.scratch.rate = rate;
        self.host.playback.scrub(to, rate, hold);
    }

    /// Only the scratched clip is heard while the hand is on it: the
    /// engine is given that clip's sound alone, and the timeline's own
    /// afterwards. The picture of the other lanes still shows.
    fn scratch_solo(&mut self, on: bool) {
        if on == self.scratch.solo {
            return;
        }
        if !on {
            self.scratch.solo = false;
            self.sync_audio();
            return;
        }
        let Some((_, start, len)) = self.scratch_target() else {
            return;
        };
        if self.scratch.mix_all
            && let Some(picture) = self.scratch_picture(start, len)
            && let Some(mix) = self.scratch_mix(&picture)
            && let Some(session) = self.session.as_ref()
        {
            self.host.playback.set_clips(
                std::path::PathBuf::from(session.path()),
                audio_specs(&[mix]),
            );
            self.scratch.solo = true;
            return;
        }
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let all = session.flattened_clips();
        let picture = all
            .iter()
            .find(|clip| {
                clip.kind == concat_export::ClipKind::Video
                    && (clip.start - start).abs() < 1e-3
                    && (clip.duration - len).abs() < 1e-3
            })
            .cloned();
        let separate = picture
            .as_ref()
            .and_then(|picture| self.scratch_sound_source(picture))
            .map(|(clip, _)| clip);
        let clips: Vec<_> = all
            .into_iter()
            .filter(|clip| {
                ((clip.start - start).abs() < 1e-3 && (clip.duration - len).abs() < 1e-3)
                    || separate
                        .as_ref()
                        .is_some_and(|s| s.path == clip.path && (s.start - clip.start).abs() < 1e-3)
            })
            .collect();
        self.host.playback.set_clips(
            std::path::PathBuf::from(session.path()),
            audio_specs(&clips),
        );
        self.scratch.solo = true;
    }

    /// While a finger rests on the pad the sound goes on, repeating what is
    /// under the hand, and dies the moment it lifts.
    fn scratch_hold(&mut self) {
        if !self.scratch.down {
            self.scratch.hold_timer.stop();
            return;
        }
        let still = self
            .scratch
            .last
            .is_none_or(|(at, _)| at.elapsed() > Duration::from_millis(60));
        if still {
            self.scratch.rate = 0.0;
            self.host
                .playback
                .scrub(f64::from(self.playhead), 0.0, true);
        }
    }

    /// Everything the hand was making sound with stops.
    fn scratch_quiet(&mut self) {
        self.scratch.hold_timer.stop();
        self.scratch.last = None;
        self.host.playback.scrub_end();
        if !self.scratch.recording && self.scratch.replay.is_none() {
            self.scratch_solo(false);
        }
    }

    /// Moves the playhead to `to` inside the clip, with sound, and keeps
    /// the move if a take is being made.
    fn scratch_go(&mut self, to: f64) {
        let Some((_, start, len)) = self.scratch_target() else {
            return;
        };
        let to = to.clamp(start, start + len);
        let from = f64::from(self.playhead);
        self.seek(to as f32);
        let hold = self.scratch.down;
        self.scratch_sound(from, to, hold);
        self.scratch_note();
    }

    /// Puts the hand's present place into the take, while recording.
    fn scratch_note(&mut self) {
        if !self.scratch.recording {
            return;
        }
        let Some(began) = self.scratch.began else {
            return;
        };
        let sample = Sample {
            at: began.elapsed().as_secs_f64(),
            position: f64::from(self.playhead),
            down: self.scratch.down,
        };
        self.scratch.take.push(sample);
    }

    /// The cue strip dragged: `across` is 0 at the clip's start, 1 at its
    /// end. Finds the place before a take; during one it is only a gauge.
    pub fn scratch_cue(&mut self, across: f32) {
        if self.scratch.recording || self.scratch.replay.is_some() {
            return;
        }
        let Some((_, start, len)) = self.scratch_target() else {
            return;
        };
        self.scratch_solo(true);
        self.scratch_go(start + f64::from(across.clamp(0.0, 1.0)) * len);
    }

    /// The cue strip let go: its sound stops.
    pub fn scratch_cue_end(&mut self) {
        if !self.scratch.recording && self.scratch.replay.is_none() {
            self.scratch_quiet();
        }
    }

    /// The pad: `phase` 0 a finger lands, 1 it moves by `dx` (a fraction of
    /// the pad's width), 2 it lifts. The move is relative, so wherever the
    /// finger lands the picture does not jump; `reach` is how far a whole
    /// width goes.
    pub fn scratch_pad(&mut self, phase: i32, dx: f32) {
        if self.scratch.replay.is_some() {
            return;
        }
        match phase {
            0 => {
                self.scratch_solo(true);
                self.scratch.down = true;
                self.scratch.last = None;
                self.scratch_note();
                // The sound begins with the touch, at rest, and keeps on.
                self.host
                    .playback
                    .scrub(f64::from(self.playhead), 0.0, true);
                self.scratch.hold_timer.start(
                    slint::TimerMode::Repeated,
                    Duration::from_millis(30),
                    || {
                        crate::host::Shell::with(|shell, _| {
                            shell.studio.borrow_mut().scratch_hold();
                        });
                    },
                );
            }
            1 => {
                let to = f64::from(self.playhead) + f64::from(dx) * self.scratch.reach;
                self.scratch_go(to);
            }
            _ => {
                self.scratch.down = false;
                self.scratch_note();
                self.scratch_quiet();
            }
        }
    }

    /// Record: the take begins at once, from where the playhead is, and
    /// nothing of its start is trimmed.
    pub fn scratch_record(&mut self) {
        let Some((id, ..)) = self.scratch_target() else {
            return;
        };
        self.scratch_stop_replay();
        self.pause();
        // The hand starts on the clip: a playhead outside it comes to its
        // start, so the first move does not jump the picture.
        if let Some((_, start, len)) = self.scratch_target() {
            let at = f64::from(self.playhead);
            if at < start || at > start + len {
                self.seek(start as f32);
            }
        }
        self.scratch_solo(true);
        self.scratch.clip = Some(id);
        self.scratch.take.clear();
        self.scratch.recording = true;
        self.scratch.began = Some(Instant::now());
        self.scratch_note();
    }

    /// Stop: the take ends where it is. Nothing plays on its own after.
    pub fn scratch_stop(&mut self) {
        if self.scratch.recording {
            self.scratch.down = false;
            self.scratch_note();
            self.scratch.recording = false;
            self.scratch.began = None;
            self.scratch_quiet();
        }
        self.scratch_stop_replay();
    }

    /// Clear: the take is let go.
    pub fn scratch_clear(&mut self) {
        self.scratch_stop();
        self.scratch.take.clear();
    }

    /// The reach changed, in seconds of clip across the pad.
    pub fn scratch_set_reach(&mut self, seconds: f32) {
        self.scratch.reach = f64::from(seconds).clamp(REACH_RANGE.0, REACH_RANGE.1);
    }

    /// Play: the take, hand and sound as they were; with no take, the clip
    /// from the cue.
    pub fn scratch_play(&mut self) {
        if self.scratch.recording {
            return;
        }
        if self.scratch.replay.is_some() {
            self.scratch_stop_replay();
            return;
        }
        let Some((_, start, len)) = self.scratch_target() else {
            return;
        };
        if self.scratch.take.len() < 2 || !self.scratch_mine() {
            let at = f64::from(self.playhead);
            if at < start || at >= start + len - 0.05 {
                self.seek(start as f32);
            }
            self.play_toggle();
            return;
        }
        self.pause();
        self.scratch_solo(true);
        self.scratch.replay = Some(Instant::now());
        self.scratch.replay_last = self.scratch.take[0].position;
        self.scratch.last = None;
        self.scratch.timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(16),
            || {
                crate::host::Shell::with(|shell, app| {
                    shell.studio.borrow_mut().scratch_tick();
                    // The playhead and the picture move with the hand.
                    shell.studio.borrow().publish_lanes(&app, &shell.models);
                });
            },
        );
    }

    fn scratch_stop_replay(&mut self) {
        if self.scratch.replay.take().is_some() {
            self.scratch.timer.stop();
            self.scratch_quiet();
        }
    }

    /// One step of the replay: where the hand was at this moment of the
    /// take, with the sound of getting there.
    pub fn scratch_tick(&mut self) {
        let Some(began) = self.scratch.replay else {
            return;
        };
        let now = began.elapsed().as_secs_f64();
        let take = &self.scratch.take;
        let end = take.last().map_or(0.0, |sample| sample.at);
        let (position, hold) = match take.iter().position(|sample| sample.at > now) {
            None => take
                .last()
                .map_or((0.0, false), |sample| (sample.position, false)),
            Some(0) => (take[0].position, take[0].down),
            Some(next) => {
                let (a, b) = (take[next - 1], take[next]);
                let span = (b.at - a.at).max(1e-6);
                (
                    a.position + (b.position - a.position) * ((now - a.at) / span),
                    a.down,
                )
            }
        };
        let from = self.scratch.replay_last;
        self.scratch.replay_last = position;
        self.seek(position as f32);
        self.scratch_sound(from, position, hold);
        if now >= end {
            self.scratch_stop_replay();
        }
    }

    /// Makes the take into a clip: the picture drawn along the hand's path,
    /// the sound the pad's grains made, joined as one file in the project's
    /// `scratch` folder with its recipe, and put on the timeline above the
    /// scratched clip, which is left as it was. On a worker; see
    /// [`Studio::scratch_baked`].
    pub fn scratch_bake(&mut self) {
        if self.scratch.baking
            || self.scratch.recording
            || self.scratch.take.len() < 2
            || !self.scratch_mine()
        {
            return;
        }
        let Some((_, start, len)) = self.scratch_target() else {
            return;
        };
        let Some((clip, folder)) = self.session.as_ref().and_then(|session| {
            let clip = session.flattened_clips().into_iter().find(|clip| {
                clip.kind == concat_export::ClipKind::Video
                    && (clip.start - start).abs() < 1e-3
                    && (clip.duration - len).abs() < 1e-3
            })?;
            Some((clip, std::path::Path::new(session.path()).join("scratch")))
        }) else {
            return;
        };
        if !clip.speed_curve.is_empty() {
            self.notify(&t("scratch.bakeSpeed"), true);
            return;
        }
        let take = self
            .scratch
            .take
            .iter()
            .map(|sample| concat_host::scratch_recipe::Moment {
                at: sample.at,
                place: (sample.position - start) * clip.speed,
                down: sample.down,
            })
            .collect();
        let mixed = if self.scratch.mix_all {
            self.scratch_mix(&clip).and_then(|mix| {
                let origin = self.scratch.mix.as_ref()?.1;
                Some(concat_host::scratch_recipe::SoundSource {
                    media: mix.path,
                    source_start: start - origin,
                    pace: 1.0 / clip.speed.abs().max(1e-3),
                })
            })
        } else {
            None
        };
        let sound = mixed.or_else(|| {
            self.scratch_sound_source(&clip)
                .map(
                    |(audio, source_start)| concat_host::scratch_recipe::SoundSource {
                        media: audio.path.clone(),
                        source_start,
                        pace: 1.0,
                    },
                )
        });
        let recipe = concat_host::scratch_recipe::Recipe {
            sound,
            media: clip.path.clone(),
            source_start: clip.source_start,
            reach: self.scratch.reach,
            grain_ms: self.prefs.scrub_grain(),
            take,
        };
        let size = self.output_size();
        let rate = custom_rate(f64::from(self.frame_rate()));
        let at = start;
        self.scratch.baking = true;
        crate::host::spawn_export(
            move || {
                let stem = concat_host::scratch_bake::free_stem(&folder);
                let cancel = std::sync::atomic::AtomicBool::new(false);
                concat_host::scratch_bake::bake(
                    &recipe,
                    &folder,
                    &stem,
                    size,
                    rate,
                    &cancel,
                    |_| {},
                )
                .map(|baked| (baked, stem))
            },
            move |studio, _, _, result| studio.scratch_baked(result, at),
        );
    }

    /// A bake is done: its file goes into the bin and onto the timeline at
    /// `at`, on the first lane that is free there - the picture and the
    /// sound a pair, as any footage with sound is - and is selected.
    fn scratch_baked(
        &mut self,
        result: Result<(concat_host::scratch_bake::Baked, String), concat_core::Halt>,
        at: f64,
    ) {
        self.scratch.baking = false;
        let (baked, stem) = match result {
            Ok(done) => done,
            Err(concat_core::Halt::Cancelled) => return,
            Err(concat_core::Halt::Failed(error)) => {
                self.notify(&tf("scratch.bakeFailed", &[&error]), true);
                return;
            }
        };
        let path = baked.files.video.to_string_lossy().into_owned();
        let summary = match concat_host::media::probe(&path) {
            Ok(summary) => summary,
            Err(error) => {
                self.notify(&tf("scratch.bakeFailed", &[&error]), true);
                return;
            }
        };
        let created = self.apply(Command::AddMedia {
            media: summary.to_new_media(),
        });
        let Some(media) = created
            .and_then(|id| id.typed::<MediaId>())
            .or_else(|| doc_view::media_at_path(self.committed(), &path).map(|(id, _)| id))
        else {
            return;
        };
        let clip = self.apply(Command::AddClipAtFirstFree {
            media,
            start: doc_view::tick(at),
        });
        if let Some(id) = clip {
            self.selection = vec![id.to_string()];
        }
        self.notify(&tf("scratch.baked", &[&stem]), false);
    }

    /// The Scratch tab's word to the window: whether it can work, where the
    /// cue stands, and the take drawn on a unit square.
    pub(super) fn publish_scratch(&self, app: &App) {
        let global = app.global::<crate::ui::Scratch>();
        let target = self.scratch_target();
        global.set_usable(target.is_some());
        global.set_recording(self.scratch.recording);
        global.set_replaying(self.scratch.replay.is_some());
        let mine = self.scratch_mine();
        global.set_has_take(mine && self.scratch.take.len() > 1);
        global.set_baking(self.scratch.baking);
        global.set_reach(self.scratch.reach as f32);
        global.set_mix_all(self.scratch.mix_all);
        let Some((_, start, len)) = target else {
            global.set_cue_at(-1.0);
            global.set_take_path(Default::default());
            return;
        };
        let across = (f64::from(self.playhead) - start) / len.max(1e-6);
        global.set_cue_at(if (0.0..=1.0).contains(&across) {
            across as f32
        } else {
            -1.0
        });
        let take: &[Sample] = if mine { &self.scratch.take } else { &[] };
        let end = take.last().map_or(0.0, |sample| sample.at).max(1e-3);
        let mut path = String::new();
        let (mut low, mut high) = (1.0_f64, 0.0_f64);
        for (index, sample) in take.iter().enumerate() {
            let y = ((sample.position - start) / len.max(1e-6)).clamp(0.0, 1.0);
            low = low.min(y);
            high = high.max(y);
            let _ = write!(
                path,
                "{} {:.4} {:.4} ",
                if index == 0 { 'M' } else { 'L' },
                sample.at / end,
                1.0 - y
            );
        }
        global.set_take_path(path.trim_end().into());
        global.set_range_low(if take.is_empty() { 0.0 } else { low as f32 });
        global.set_range_high(if take.is_empty() { 0.0 } else { high as f32 });
    }
}
