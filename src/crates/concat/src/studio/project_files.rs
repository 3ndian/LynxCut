// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors
//! Projects: opening, saving, recents and templates.

use super::*;

impl Studio {
    // ── projects ──

    /// Opens a project as the session and leaves the launch screen, or
    /// says why it could not.
    pub fn open_project(&mut self, info: ProjectInfo) -> Result<(), String> {
        let name = info.name.clone();
        let began = std::time::Instant::now();
        let opened = self.open_project_timed(info);
        match &opened {
            Ok(()) => {
                if self.session.is_some() {
                    let doc = self.committed();
                    let tracks = match doc_view::lanes(doc).len() {
                        1 => "1 track".to_owned(),
                        count => format!("{count} tracks"),
                    };
                    log::info!(
                        "project: opened {name} in {} · {tracks}, {}, {}",
                        concat_log::span(began.elapsed()),
                        clips_of(doc_view::items(doc).len()),
                        concat_log::span(std::time::Duration::from_secs_f64(
                            doc_view::secs(doc_view::duration(doc)).max(0.0)
                        )),
                    );
                }
            }
            Err(error) => {
                let left = if self.session.is_some() {
                    format!("{} stays open", self.project_name)
                } else {
                    "the launch screen stays up".to_owned()
                };
                log::error!("project: opening {name} failed: {error}; {left}");
            }
        }
        // Edits a crash left in a recovery copy are offered back.
        if opened.is_ok()
            && let Some(session) = self.session.as_ref()
            && concat_host::session::recovery_waiting(std::path::Path::new(session.path()))
        {
            log::info!("project: {name} has a recovery copy newer than its file");
            self.confirm = Some(Confirm::RestoreRecovery);
        }
        // A Text to speech pane the layout brought back, or one the last
        // project left up, opens on this project's selection and bin.
        if opened.is_ok() && self.dock.contains(crate::ui::PaneKind::Speech) && !self.speech.running
        {
            self.handle(crate::panes::Msg::Speech(
                crate::panes::speech::SpeechMsg::Open,
            ));
        }
        opened
    }

    /// The project in the folder at `path`, read and opened: what Open and
    /// Recents do. A folder that will not read says so in the log as
    /// [`Studio::open_project`] does for one that will not open.
    pub fn open_project_at(&mut self, path: &str) -> Result<(), String> {
        let info = projects::open(path).inspect_err(|error| {
            let left = if self.session.is_some() {
                format!("{} stays open", self.project_name)
            } else {
                "the launch screen stays up".to_owned()
            };
            log::error!(
                "project: reading {} failed: {error}; {left}",
                file_name_of(path)
            );
        })?;
        self.open_project(info)
    }

    /// [`Studio::open_project`], which says how it went.
    fn open_project_timed(&mut self, info: ProjectInfo) -> Result<(), String> {
        log::debug!("project: opening {}", info.path);
        // File › Open and Recents from a window with a project in it: that
        // project is closed first, as a close would - saved, its folder let
        // go, its jobs stopped. Swapping the session alone dropped what the
        // last autosave had not written yet and kept the old folder locked
        // against every other Concat for the rest of the run. A save that
        // fails keeps it open and the other one shut.
        if let Some(open) = self
            .session
            .as_ref()
            .map(|session| session.path().to_owned())
        {
            if same_folder(&open, &info.path) {
                log::debug!("project: {} is already open", info.name);
                return Ok(());
            }
            self.save_and_release(true)
                .map_err(|error| tf("studio.couldNotSave", &[&error]))?;
        }
        match self
            .host
            .open_projects
            .claim(&info.path, concat_api::Holder::Window)
        {
            Ok(()) => {}
            Err(concat_api::Refusal::Here(_)) => {
                return Err(t("studio.projectOpenThroughRemote"));
            }
            // Another process has it - a second window, an agent's
            // `concat --mcp`, the CLI - and two saving one folder lose
            // each other's work.
            Err(concat_api::Refusal::Elsewhere(owner)) => {
                let pid = owner
                    .pid
                    .map(|pid| pid.to_string())
                    .unwrap_or_else(|| "?".to_owned());
                log::debug!("project: {} is held by process {pid}", info.path);
                return Err(tf("studio.projectOpenElsewhere", &[&pid]));
            }
        }
        // When the project was last saved, read before anything opening it
        // can write: what tells a voiceover it lost from one taken out of
        // it; see `voiceover::lost_takes`.
        let saved = std::fs::metadata(projects::manifest_path(std::path::Path::new(&info.path)))
            .and_then(|meta| meta.modified())
            .ok();
        match Session::open_info(&info) {
            Ok(session) => {
                if let Err(error) = projects::remember(&self.host.dirs.config, &info) {
                    log::warn!(
                        "project: adding {} to Recents failed: {error}; it opens all the same",
                        info.name
                    );
                }
                self.pause();
                // The proxies of media no longer in the project, or read
                // as a range they no longer are, go now: nothing else
                // sweeps cache/proxy.
                let project_dir = std::path::Path::new(session.path());
                let document = session.document();
                let kept: HashSet<std::path::PathBuf> = doc_view::bin(&document)
                    .filter_map(|(_, item)| {
                        concat_host::proxy::path_for(
                            project_dir,
                            &item.path,
                            item.range.as_ref().and_then(concat_export::engine_range),
                            matches!(item.color, model::ColorSpace::Hlg | model::ColorSpace::Pq),
                        )
                    })
                    .collect();
                let swept = concat_host::proxy::sweep(project_dir, &kept);
                if swept > 0 {
                    log::debug!(
                        "project: {swept} stale proxies swept from {}",
                        project_dir.display()
                    );
                }
                self.session = Some(session);
                self.mark_in = None;
                self.mark_out = None;
                self.refresh_document();
                // The relink dialog belongs to the project that opened it;
                // this project's own check follows below.
                self.relink = Default::default();
                self.unread_pending = None;
                crate::host::next_project_epoch();
                self.forget_art();
                self.art_failed.clear();
                self.art_stamp = None;
                self.proxied.clear();
                self.echo = None;
                self.dirty = false;
                self.project_name = info.name.clone();
                self.export.name = projects::folder_name(&info.name);
                // Destination: a Browse pick remembered for this project, or
                // the project folder - also when the pick has since gone (a
                // drive unplugged, a folder deleted), so an export is never
                // sent somewhere it cannot be written. Resolution is set when
                // the sheet opens.
                self.export.folder = self
                    .prefs
                    .export_folders
                    .get(&info.path)
                    .filter(|folder| std::path::Path::new(folder.as_str()).is_dir())
                    .cloned()
                    .unwrap_or_else(|| info.path.clone());
                self.selection.clear();
                self.transition_selected = None;
                self.media.selected.clear();
                self.playhead = 0.0;
                self.handle(crate::panes::Msg::Timeline(
                    crate::panes::timeline::TimelineMsg::Reset,
                ));
                self.on_start = false;
                self.handle(crate::panes::Msg::Monitor(
                    crate::panes::monitor::MonitorMsg::Opened,
                ));
                self.recents = projects::recents(&self.host.dirs.config);
                self.host.monitor.clear();
                self.audition = None;
                self.revision += 1;
                self.flat = None;
                self.sync_audio();
                self.request_media_art();
                self.request_preview();
                self.ensure_cutouts();
                self.ensure_stabilizers();
                self.ensure_voices();
                self.ensure_regions();
                self.restore_view();

                // Effects this build no longer has, named once as the project
                // opens: their links stay in the clips, marked not installed.
                let retired = retired_effects(self.committed());
                if !retired.is_empty() {
                    self.notify(&tf("studio.retiredEffects", &[&retired.join(", ")]), false);
                }
                // Effects that open as the ones standing in for them: the
                // document changes when it is next saved, so say so.
                let upgraded = self
                    .session
                    .as_ref()
                    .map(|session| upgraded_effects(session.upgraded()))
                    .unwrap_or_default();
                if !upgraded.is_empty() {
                    self.notify(
                        &tf("studio.upgradedEffects", &[&upgraded.join(", ")]),
                        false,
                    );
                }
                // Parts of the file this build cannot read - from a newer
                // Concat, or damaged - are kept in it unchanged, and the
                // person told once, after the other notices of this open.
                // A project of an earlier Concat, just made into one of
                // this one, is said instead: its document is new, so it
                // has nothing unread.
                let unread = self.session.as_ref().and_then(|session| {
                    session
                        .imported()
                        .map(earlier_notice)
                        .or_else(|| unread_notice(session.notes()))
                });

                // Log missing media to file for debugging
                if self.session.is_some() {
                    let missing = crate::panes::relink::missing_media(self.committed());
                    if !missing.is_empty() {
                        let log_path = std::path::Path::new(&info.path)
                            .join("cache")
                            .join("missing_media.log");
                        if let Ok(mut file) = std::fs::File::create(&log_path) {
                            use std::io::Write;
                            let _ = writeln!(file, "{} media files missing:", missing.len());
                            for m in &missing {
                                let _ = writeln!(file, "  - {} ({})", m.name, m.path);
                            }
                        }

                        self.handle(crate::panes::Msg::Relink(
                            crate::panes::relink::RelinkMsg::Show(missing),
                        ));
                    }
                }
                // The relink dialog opening now would hide the notice while
                // the person deals with it: it waits for the dialog to close.
                if let Some(notice) = unread {
                    if self.relink.open {
                        self.unread_pending = Some(notice);
                    } else {
                        self.warn(&notice);
                    }
                }
                // Voiceovers still recording when Concat last let this
                // project go without them - a crash, a quit without saving
                // - go back in Media.
                crate::panes::voiceover::recover_lost_takes(self, saved);
                Ok(())
            }
            Err(error) => {
                self.host.open_projects.release(&info.path);
                Err(error)
            }
        }
    }

    /// Looks for media the open project can no longer find, and opens the
    /// relink dialog on whatever is missing that the user has not already
    /// dismissed.
    ///
    /// Runs when the window is brought back to the front - the moment a
    /// person returns from moving a file - since the check
    /// [`Studio::open_project`] makes cannot see a file that went away
    /// afterwards: the bin and the timeline keep the item, the preview
    /// only fails to read it, and nothing else would say why.
    ///
    /// Returns whether the dialog changed, so the caller publishes only
    /// when there is something new to show.
    pub fn check_missing_media(&mut self) -> bool {
        if self.on_start || self.session.is_none() {
            return false;
        }
        let missing = crate::panes::relink::missing_media(self.committed());
        let before: Vec<String> = self
            .relink
            .items
            .iter()
            .map(|item| item.id.clone())
            .collect();
        let was_open = self.relink.open;
        self.handle(crate::panes::Msg::Relink(
            crate::panes::relink::RelinkMsg::Recheck(missing),
        ));
        let after: Vec<String> = self
            .relink
            .items
            .iter()
            .map(|item| item.id.clone())
            .collect();
        self.relink.open != was_open || before != after
    }

    /// Clears all cached artwork and waveforms from the current project.
    pub fn clear_project_cache(&mut self) {
        let Some(path) = self
            .session
            .as_ref()
            .map(|session| session.path().to_string())
        else {
            return;
        };
        match concat_host::projects::clear_cache(&path) {
            Ok(count) => self.notify(&format!("Cleared {count} cache files"), false),
            Err(error) => self.notify(&format!("Cache clear failed: {error}"), true),
        }
        self.request_media_art();
        self.request_preview();
    }

    /// Keeps where the open project stands - the playhead and the
    /// timeline's scroll and zoom - in the settings, under the project's
    /// folder, so the next open of it lands here.
    pub fn remember_view(&mut self) {
        let Some(path) = self
            .session
            .as_ref()
            .map(|session| session.path().to_owned())
        else {
            return;
        };
        // The rows that are anything but plain: a size picked, a height
        // dragged, a lock. Sorted, so the same view compares equal and is
        // not written again.
        let mut rows: Vec<crate::prefs::SavedRow> = self
            .lanes
            .lane_view
            .iter()
            .filter(|(_, row)| row.locked || row.custom.is_some() || row.size != TrackSize::Auto)
            .map(|(lane, row)| crate::prefs::SavedRow {
                lane: lane.clone(),
                size: match row.size {
                    TrackSize::Auto => 0,
                    TrackSize::Small => 1,
                    TrackSize::Medium => 2,
                    TrackSize::Large => 3,
                },
                custom: row.custom,
                locked: row.locked,
            })
            .collect();
        rows.sort_by(|a, b| a.lane.cmp(&b.lane));
        let view = crate::prefs::ProjectView {
            playhead: self.playhead,
            scroll_left: self.lanes.scroll_left,
            seconds_per_pixel: self.lanes.seconds_per_pixel,
            rows,
        };
        if self.prefs.set_project_view(&path, view) {
            self.prefs.save(&self.host.dirs);
        }
    }

    /// Puts the playhead and the timeline's view where the project that has
    /// just opened was left, when it is remembered.
    fn restore_view(&mut self) {
        let Some(path) = self
            .session
            .as_ref()
            .map(|session| session.path().to_owned())
        else {
            return;
        };
        let Some(view) = self.prefs.project_views.get(&path).cloned() else {
            return;
        };
        if view.seconds_per_pixel.is_finite() && view.seconds_per_pixel > 0.0 {
            self.lanes.seconds_per_pixel = view.seconds_per_pixel;
        }
        // The rows as they were drawn: sizes, dragged heights and locks,
        // for the lanes this project still has.
        let lanes: std::collections::HashSet<String> = doc_view::lanes(self.doc())
            .into_iter()
            .map(|lane| lane.to_string())
            .collect();
        for row in &view.rows {
            if !lanes.contains(&row.lane) {
                continue;
            }
            let entry = self.lanes.lane_view.entry(row.lane.clone()).or_default();
            entry.size = match row.size {
                1 => TrackSize::Small,
                2 => TrackSize::Medium,
                3 => TrackSize::Large,
                _ => TrackSize::Auto,
            };
            entry.custom = row
                .custom
                .filter(|height| height.is_finite())
                .map(|height| height.clamp(28.0, 320.0));
            entry.locked = row.locked;
        }
        let end = self.duration().max(0.0);
        let playhead = if view.playhead.is_finite() {
            view.playhead.clamp(0.0, end)
        } else {
            0.0
        };
        self.seek(playhead);
        if view.scroll_left.is_finite() && !self.lanes.centred {
            self.lanes.scroll_left = view.scroll_left.max(0.0);
        }
    }

    /// Saves, then closes the session and returns to the launch screen.
    ///
    /// A save that fails returns its reason and stops short of the close:
    /// the session, its running jobs and the autosave timer are left as they
    /// were, so a caller that was about to hide the window or quit can keep
    /// it up rather than drop unsaved work on the floor. Not untouched, to be
    /// exact - the close flushes a half-typed commit and pauses playback
    /// before it saves, and a failed save leaves those two as done. What a
    /// failure does not reach is the teardown: the worker cancellations, the
    /// job lists, the autosave timer and the session itself.
    pub fn close_project(&mut self) -> Result<(), String> {
        let leaving = std::mem::replace(&mut self.leaving, Leaving::Quit);
        // Words still being typed count as changes.
        self.flush_commit();
        // With changes no Save has written, and the setting not saving every
        // change, the person is asked: the window stays up and the sheet
        // goes on to the way out that asked (`Studio::leave`).
        if self.session.is_some() && self.dirty && !self.prefs.saves_every_change() {
            self.confirm = Some(Confirm::UnsavedChanges { leaving });
            return Err("unsaved changes".to_owned());
        }
        self.save_and_release(false).inspect_err(|error| {
            self.notify(&tf("studio.couldNotSave", &[error]), true);
        })
    }

    /// [`Studio::close_project`] for a way out that cannot ask - the system
    /// ending the app (a Mac's Quit from the Dock or menu): with unsaved
    /// changes the project's own file is left as the last Save made it, and
    /// the changes go in the recovery copy, which the next open offers back.
    pub fn close_project_unasked(&mut self) -> Result<(), String> {
        self.save_and_release(true).inspect_err(|error| {
            self.notify(&tf("studio.couldNotSave", &[error]), true);
        })
    }

    /// The name of the open project when quitting would leave changes no Save
    /// has written - the case the system's Quit (Cmd+Q) must ask about.
    pub fn quit_question(&self) -> Option<String> {
        (self.session.is_some() && self.dirty && !self.prefs.saves_every_change())
            .then(|| self.project_name.clone())
    }

    /// The system ending the app, once the person has answered: saved first
    /// when they said so, and where that fails, or they declined, kept in the
    /// recovery copy as [`Studio::close_project_unasked`] does.
    pub fn quit_answered(&mut self, save: bool) -> Result<(), String> {
        if save && self.save_and_release(false).is_ok() {
            return Ok(());
        }
        self.close_project_unasked()
    }

    /// [`Studio::close_project`] without the notice: the project saved, then
    /// let go, or left open when the save fails.
    fn save_and_release(&mut self, unasked: bool) -> Result<(), String> {
        log::debug!("project: closing {}", self.project_name);
        // Words still being typed land in the save, not on the floor.
        self.flush_commit();
        // So does a voiceover still being recorded, or stopped a moment ago
        // and not landed yet: put in this project's bin and on its
        // timeline as Stop would, for the save below to keep. Left to
        // Stop's own way, it was dropped on its way back and its file sat
        // in the audio folder unseen.
        if self.voiceover.holds_take() {
            self.handle(crate::panes::Msg::Voiceover(
                crate::panes::voiceover::VoiceoverMsg::ProjectClosing,
            ));
        }
        self.pause();
        // Where the project was left, for its next open.
        self.remember_view();
        // Saved before the workers are cancelled: a close that cannot be
        // written is not a close, and the jobs it would have stopped are
        // not ours to throw away.
        if let Some(session) = self.session.as_mut() {
            let pending = session.prepare_save(None);
            if unasked && self.dirty && !self.prefs.saves_every_change() {
                // Nobody pressed Save, and nobody was asked: the changes
                // are kept beside the project and the file is not touched.
                if let Err(error) = concat_host::session::write_recovery(&pending) {
                    log::error!(
                        "project: keeping {}'s changes to close it failed: {error}; it stays open",
                        self.project_name
                    );
                    return Err(error);
                }
                log::info!(
                    "project: {} closed with unsaved changes kept in its recovery copy",
                    self.project_name
                );
            } else {
                if let Err(error) = concat_host::session::write_save(&pending) {
                    log::error!(
                        "project: saving {} to close it failed: {error}; it stays open",
                        self.project_name
                    );
                    return Err(error);
                }
                // What the recovery copy kept is in the file now.
                concat_host::session::clear_recovery(&pending.folder);
            }
        }
        let name = self.session.is_some().then(|| self.project_name.clone());
        self.release_project();
        if let Some(name) = name {
            log::info!("project: closed {name}");
        }
        Ok(())
    }

    /// Asks whether to quit though the project could not be saved: the
    /// window's ways out call it when `close_project` refused.
    pub fn offer_quit_without_saving(&mut self, error: String) {
        // The question about unsaved changes is already up: this was only
        // `close_project` saying it asked.
        if matches!(self.confirm, Some(Confirm::UnsavedChanges { .. })) {
            return;
        }
        self.confirm = Some(Confirm::QuitWithoutSaving { error });
    }

    /// Lets the open project go, unsaved: what `close_project` does once
    /// the save has landed, and what quitting without saving does instead.
    pub(super) fn release_project(&mut self) {
        self.retime.clear();
        self.host.cutouts.cancel();
        self.host.stabilizers.cancel();
        self.host.enhancers.cancel();
        self.host.reversers.cancel();
        self.enhance_jobs.clear();
        self.enhance_preview = None;
        self.enhance_previewing = None;
        self.enhance_ticked.clear();
        self.reverse_jobs.clear();
        self.cancel_merge();
        self.cutout_jobs.clear();
        self.stabilize_jobs.clear();
        self.stabilize_retry.clear();
        self.failed_analyses.clear();
        self.cancel_voices();
        self.region_job = None;
        self.picking = None;
        self.autosave.stop();
        // The launch screen's card for this project is read again: the
        // edit just made may have moved its first frame and its length.
        // The old poster stays up until the new one replaces it.
        if let Some(session) = self.session.as_ref() {
            self.lengths.remove(session.path());
        }
        if let Some(session) = self.session.as_ref() {
            self.host.open_projects.release(session.path());
        }
        self.session = None;
        self.mark_in = None;
        self.mark_out = None;
        self.refresh_document();
        // Whatever a worker still brings back for this project is dropped
        // at delivery; the sheets that were waiting on one stop waiting.
        crate::host::next_project_epoch();
        self.forget_art();
        self.art_failed.clear();
        self.art_stamp = None;
        self.proxied.clear();
        self.captions.running = false;
        self.captions.pace = Default::default();
        self.speech.running = false;
        self.speech.pace = Default::default();
        // No dialog about files the project that just closed could not
        // find stays up over the launch screen.
        self.relink = Default::default();
        self.source = None;
        // A take running as the project closes without a save - Quit
        // without saving - stops, keeping its file for the next open to
        // put back; the next project's speakers are not left silent.
        self.voiceover = Default::default();
        self.host.playback.set_muted(false);
        self.echo = None;
        self.dirty = false;
        self.selection.clear();
        self.transition_selected = None;
        self.gesture = Gesture::None;
        self.handle(crate::panes::Msg::Monitor(
            crate::panes::monitor::MonitorMsg::Closed,
        ));
        self.host.monitor.clear();
        self.audition = None;
        self.revision += 1;
        self.flat = None;
        self.host
            .playback
            .set_clips(std::path::PathBuf::new(), Vec::new());
        self.on_start = true;
        self.recents = projects::recents(&self.host.dirs.config);
    }

    /// Posters, and the running time, for the recents not yet looked at,
    /// read on a worker. A missing folder has neither to give.
    pub(super) fn request_posters(&mut self) {
        let wanted: Vec<String> = self
            .recents
            .iter()
            .filter(|recent| recent.present)
            .map(|recent| recent.info.path.clone())
            .filter(|path| !self.lengths.contains_key(path) && !self.posters_pending.contains(path))
            .collect();
        for path in wanted {
            self.posters_pending.insert(path.clone());
            spawn(
                move || {
                    let cached = media::poster_cache(&path);
                    // A project with no poster - nothing on it, or nothing
                    // but black - keeps the film mark; see `poster_frame`.
                    let made = media::poster_frame(&path).is_ok();
                    let length = media::timeline_seconds(&path);
                    (path, made.then_some(cached), length)
                },
                |studio, _, _, (path, cached, length)| {
                    studio.posters_pending.remove(&path);
                    if let Some(poster) = cached.and_then(|cached| image_at(&cached)) {
                        studio.posters.insert(path.clone(), poster);
                    }
                    studio.lengths.insert(path, length);
                },
            );
        }
    }

    /// Routes one message to its pane and applies it. The pane is taken out
    /// of the studio for the duration, so its `update` can be handed the
    /// rest of the window without borrowing itself twice; a pane never
    /// reads its own slot on the studio.
    pub fn handle(&mut self, msg: crate::panes::Msg) {
        // The activity trail: what the person did, for the log. A burst
        // - a wheel's zooms - is one line and a count; see `Burst`.
        if let Some(activity) = crate::panes::activity(&msg) {
            self.note_activity(activity);
        }
        match msg {
            crate::panes::Msg::Export(msg) => {
                let mut pane = std::mem::take(&mut self.export);
                pane.update(msg, self);
                self.export = pane;
            }
            crate::panes::Msg::Settings(msg) => {
                let mut pane = std::mem::take(&mut self.settings);
                pane.update(msg, self);
                self.settings = pane;
            }
            crate::panes::Msg::Captions(msg) => {
                let mut pane = std::mem::take(&mut self.captions);
                pane.update(msg, self);
                self.captions = pane;
            }
            crate::panes::Msg::Speech(msg) => {
                let mut pane = std::mem::take(&mut self.speech);
                pane.update(msg, self);
                self.speech = pane;
                self.speech_to_dock();
            }
            crate::panes::Msg::Voiceover(msg) => {
                let mut pane = std::mem::take(&mut self.voiceover);
                pane.update(msg, self);
                self.voiceover = pane;
            }
            crate::panes::Msg::Sounds(msg) => {
                let mut pane = std::mem::take(&mut self.sounds);
                pane.update(msg, self);
                self.sounds = pane;
            }
            crate::panes::Msg::Relink(msg) => {
                let mut pane = std::mem::take(&mut self.relink);
                pane.update(msg, self);
                self.relink = pane;
                // However the dialog closed - every file found, the last one
                // removed, dismissed - the notice it held back goes up now.
                if !self.relink.open
                    && let Some(notice) = self.unread_pending.take()
                {
                    self.warn(&notice);
                }
            }
            crate::panes::Msg::Project(msg) => {
                let mut pane = std::mem::take(&mut self.project_sheet);
                pane.update(msg, self);
                self.project_sheet = pane;
            }
            crate::panes::Msg::Start(msg) => {
                let mut pane = std::mem::take(&mut self.start);
                pane.update(msg, self);
                self.start = pane;
            }
            crate::panes::Msg::Media(msg) => {
                let mut pane = std::mem::take(&mut self.media);
                pane.update(msg, self);
                self.media = pane;
            }
            crate::panes::Msg::Monitor(msg) => {
                let mut pane = std::mem::take(&mut self.monitor);
                pane.update(msg, self);
                self.monitor = pane;
            }
            crate::panes::Msg::Timeline(msg) => {
                let mut pane = std::mem::take(&mut self.lanes);
                pane.update(msg, self);
                self.lanes = pane;
            }
        }
    }
}

/// What the person is told when part of the project opened cannot be shown,
/// or None when all of it can.
/// The open's notes are the document's own words - what it set aside or
/// put right, and where - said in full in the notice, each once.
pub(super) fn unread_notice(notes: &[concat_doc::file::Note]) -> Option<String> {
    let mut said: Vec<String> = Vec::new();
    for note in notes {
        let line = note.to_string();
        if !said.contains(&line) {
            said.push(line);
        }
    }
    (!said.is_empty()).then(|| tf("studio.unreadKept", &[&said.join("; ")]))
}

/// What the person is told when the project opened was made with an
/// earlier Concat: that it is one of this Concat's now, that its original
/// file is kept in the project folder, and how many parts came over only
/// approximately. The log lists each of those.
pub(super) fn earlier_notice(notes: &[concat_doc::file::Note]) -> String {
    match notes.len() {
        0 => t("studio.earlierProject"),
        1 => t("studio.earlierProjectOne"),
        n => tf("studio.earlierProjectMany", &[&n.to_string()]),
    }
}

/// The Details panel's short count of what the project holds and cannot
/// show, or empty when it shows everything.
pub(super) fn unread_count(notes: &[concat_doc::file::Note]) -> String {
    match notes.len() {
        0 => String::new(),
        1 => t("configPane.notShownPartOne"),
        n => tf("configPane.notShownPartsMany", &[&n.to_string()]),
    }
}

#[cfg(test)]
mod tests {
    use super::{earlier_notice, unread_count, unread_notice};
    use concat_doc::file::Note;

    #[test]
    fn a_project_of_an_earlier_concat_says_how_many_parts_came_over_approximately() {
        let note = Note {
            place: "clip \"a.mov\"".to_owned(),
            what: "its speed curve is approximated".to_owned(),
        };
        let none = earlier_notice(&[]);
        let one = earlier_notice(std::slice::from_ref(&note));
        let three = earlier_notice(&[note.clone(), note.clone(), note]);
        assert!(!none.is_empty());
        assert!(none != one && one != three);
        assert!(three.contains('3'), "{three}");
    }

    #[test]
    fn a_project_that_opened_whole_says_nothing() {
        assert_eq!(unread_notice(&[]), None);
        assert_eq!(unread_count(&[]), "");
    }

    #[test]
    fn each_note_is_said_once() {
        let note = Note {
            place: "item c12".to_owned(),
            what: "an effect this build cannot read is kept".to_owned(),
        };
        let notice = unread_notice(&[note.clone(), note.clone()]).expect("a notice");
        assert_eq!(notice.matches("item c12").count(), 1);
        assert!(!unread_count(&[note]).is_empty());
    }
}
