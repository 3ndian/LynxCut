// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors
//! Gestures in flight: drags, trims and moves, previewed on the echo.
//!
//! A drag on the lanes is previewed by making the edit it would end in on
//! the document as it stands, without recording it: the echo is what the
//! release would leave, by the same rules, so where a clip is drawn is
//! where it lands.

use super::*;

/// How far a pressed clip must travel before it moves or trims.
const DRAG_DEAD_ZONE: f32 = 4.0;

fn in_dead_zone(seconds: f32, pixels: f32, seconds_per_pixel: f32) -> bool {
    seconds.abs() / seconds_per_pixel.max(f32::EPSILON) < DRAG_DEAD_ZONE
        && pixels.abs() < DRAG_DEAD_ZONE
}

/// Every start moved by one shift, held so the earliest is not before
/// zero: the group keeps its shape against the start of the timeline.
fn shifted_starts(starts: &[Tick], shift: TickDur) -> Vec<Tick> {
    let earliest = starts.iter().copied().min().unwrap_or(Tick::ZERO);
    let shift = shift.max(Tick::ZERO - earliest);
    starts.iter().map(|start| *start + shift).collect()
}

impl Studio {
    // ── gestures ──

    /// A press resolves the selection before anything moves, so a drag that
    /// starts on an already-selected clip carries the whole set.
    pub fn clip_pressed(&mut self, id: &str, additive: bool, edge: i32) {
        let Some(clip) = self.clip(id).cloned() else {
            return;
        };
        if self.lane_locked(clip.lane) {
            return;
        }
        // Whatever the inspector still holds for the clip selected until
        // now lands before the selection moves: a commit flushed after the
        // change would look for it on the newly selected clip and lose it.
        self.flush_commit();
        self.end_audition();
        self.media_focused = false;
        // A press on a transition's seam or handles selects the transition,
        // not the clip it rides into; a drag there still sets its length.
        if edge == 2
            && let Some(transition) = clip.cut_in.as_ref()
        {
            self.selection.clear();
            self.transition_selected = Some(id.to_owned());
            self.begin_echo();
            self.gesture = Gesture::TransitionResize {
                clip: id.to_owned(),
                original_duration: doc_view::len_secs(transition.len) as f32,
            };
            return;
        }
        self.transition_selected = None;
        let already = self.selection.iter().any(|held| held == id);
        // The clips linked with this one go where it goes.
        let mates = self.linked_with(id);
        self.selection = if additive {
            if already {
                self.selection
                    .iter()
                    .filter(|held| held.as_str() != id && !mates.contains(held))
                    .cloned()
                    .collect()
            } else {
                let mut next = self.selection.clone();
                next.push(id.to_owned());
                for mate in mates {
                    if !next.contains(&mate) {
                        next.push(mate);
                    }
                }
                next
            }
        } else if already {
            self.selection.clone()
        } else {
            let mut next = vec![id.to_owned()];
            next.extend(mates);
            next
        };

        // A press on the clip itself brings its effect handles; one on an
        // edge, to trim it, does not.
        self.handles_shown = edge < 0;
        self.begin_echo();
        // The upper half of an edge of a clip in retime mode pulls its speed.
        let retiming = std::mem::take(&mut self.retime_press);
        if retiming
            && edge >= 0
            && self.retime.contains(id)
            && self.sole_selection().is_some()
            && let Some(speed) = doc_view::constant_speed(&clip)
        {
            let (room_after, room_before) = self.retime_room(id);
            self.gesture = Gesture::Retime {
                clip: id.to_owned(),
                edge: if edge == 0 { Edge::Start } else { Edge::End },
                start: doc_view::start_s(&clip) as f32,
                duration: doc_view::len_s(&clip) as f32,
                speed,
                room_after,
                room_before,
                started: false,
            };
            return;
        }
        // The strip of an edge beside a seam rolls the cut, in trim mode or
        // out of it; the rest of the edge trims that clip alone.
        let seam = std::mem::take(&mut self.seam_press);
        if seam
            && matches!(self.edit_tool, None | Some(EditTool::Roll))
            && edge >= 0
            && let Some(roll) = self.roll_press(id, &clip, edge)
        {
            self.gesture = roll;
            return;
        }
        // A trim tool picked on its own key: a drag does that edit, and a
        // press it has no use for does nothing, so no clip is dragged off.
        if let Some(tool) = self.edit_tool {
            self.gesture = match tool {
                EditTool::Slip => self.body_press(id, TrimKind::Slip),
                EditTool::Slide => self.body_press(id, TrimKind::Slide),
                // Roll took its seam above; an edge with a trim of its own
                // is Ripple's, and anything else is not this tool's.
                EditTool::Roll => None,
                EditTool::Ripple if edge >= 0 => {
                    self.begin_edge_trim(id, &clip, edge);
                    return;
                }
                EditTool::Ripple => None,
            }
            .unwrap_or(Gesture::None);
            return;
        }
        // Trim mode: a drag on the clip is a slip, or a slide with Option.
        if self.trim_mode
            && let Some(tool) = self.trim_tool_press(id, &clip, edge)
        {
            self.gesture = tool;
            return;
        }
        // An edge pulled with several clips selected pulls the same edge of
        // each of them, by the same amount.
        if edge >= 0 && self.selection.iter().any(|held| held == id) {
            self.begin_edge_trim(id, &clip, edge);
            return;
        }
        // What moves is what is selected, and nothing else. A detached
        // sound is a clip of its own: it goes where it is dragged, and its
        // picture stays, as any two clips do. It used to travel with its
        // picture, which made Detach a split in name only (#265); the link
        // between them is kept for Reattach, not for the drag.
        let moving = if self.selection.iter().any(|held| held == id) {
            self.selection.clone()
        } else {
            vec![id.to_owned()]
        };
        let origins = moving
            .iter()
            .filter_map(|clip_id| {
                let clip = self.clip(clip_id)?;
                Some(MoveOrigin {
                    clip: clip_id.clone(),
                    row: self.row_of_lane(clip.lane),
                })
            })
            .collect();
        self.gesture = Gesture::Move {
            primary: id.to_owned(),
            origins,
            lanes: self.lane_heights(),
            started: false,
            copy: self.alt_held,
        };
    }

    /// A trim tool's key: on, or off when it is the one already on. It
    /// and trim mode are never on together.
    pub(super) fn pick_tool(&mut self, tool: EditTool, key: &str) {
        self.trim_mode = false;
        if self.edit_tool == Some(tool) {
            self.edit_tool = None;
            self.notify(&t("studio.toolOff"), false);
        } else {
            self.edit_tool = Some(tool);
            self.notify(&t(key), false);
        }
    }

    /// An edge pulled: the same edge of every selected clip that is not on
    /// a locked lane goes with it, by the same amount.
    fn begin_edge_trim(&mut self, id: &str, clip: &Item, edge: i32) {
        let with = self
            .selection
            .iter()
            .filter(|held| held.as_str() != id)
            .filter(|held| {
                self.clip(held)
                    .is_some_and(|other| !self.lane_locked(other.lane))
            })
            .cloned()
            .collect();
        self.gesture = Gesture::Trim {
            clip: id.to_owned(),
            edge: if edge == 0 { Edge::Start } else { Edge::End },
            start: doc_view::start_s(clip) as f32,
            duration: doc_view::len_s(clip) as f32,
            with,
            started: false,
        };
    }

    /// What a press in trim mode starts on a clip's body: a slip, or a
    /// slide with Option down. An edge is a ripple trim, the ordinary
    /// trim gesture with the lane closing behind it; a roll is the seam's
    /// strip, see [`Self::roll_press`].
    fn trim_tool_press(&self, id: &str, _clip: &Item, edge: i32) -> Option<Gesture> {
        if edge >= 0 {
            return None;
        }
        let kind = if self.alt_held {
            TrimKind::Slide
        } else {
            TrimKind::Slip
        };
        self.body_press(id, kind)
    }

    /// A slip of what is selected, or a slide of the one clip.
    fn body_press(&self, id: &str, kind: TrimKind) -> Option<Gesture> {
        let item = doc_view::parse::<ItemId>(id)?;
        let items = if kind == TrimKind::Slide {
            vec![item]
        } else {
            let mut picked: Vec<ItemId> = self
                .selected_ids()
                .into_iter()
                .filter(|held| {
                    doc_view::item(self.doc(), *held)
                        .is_some_and(|other| !self.lane_locked(other.lane))
                })
                .collect();
            if !picked.contains(&item) {
                picked = vec![item];
            }
            picked
        };
        Some(Gesture::TrimTool {
            kind,
            items,
            pair: None,
            delta: TickDur::ZERO,
            started: false,
        })
    }

    /// A press on the strip of an edge where a neighbour touches: a roll of
    /// that cut. None when nothing is against the edge.
    fn roll_press(&self, id: &str, clip: &Item, edge: i32) -> Option<Gesture> {
        let item = doc_view::parse::<ItemId>(id)?;
        let (start, end) = (clip.start, doc_view::end(clip));
        let mut pair = None;
        for (other_id, other) in doc_view::on_lane(self.doc(), clip.lane) {
            if other_id == item {
                continue;
            }
            if edge == 0 && doc_view::end(other) == start {
                pair = Some((other_id, item));
            }
            if edge == 1 && other.start == end {
                pair = Some((item, other_id));
            }
        }
        if let Some((left, right)) = pair
            && (self.lane_locked(clip.lane)
                || doc_view::item(self.doc(), left).is_none()
                || doc_view::item(self.doc(), right).is_none())
        {
            return None;
        }
        Some(Gesture::TrimTool {
            kind: TrimKind::Roll,
            items: Vec::new(),
            pair: Some(pair?),
            delta: TickDur::ZERO,
            started: false,
        })
    }

    /// The command a trim-mode drag amounts to at `delta`.
    fn trim_tool_command(
        kind: TrimKind,
        items: &[ItemId],
        pair: Option<(ItemId, ItemId)>,
        delta: TickDur,
    ) -> Option<Command> {
        match kind {
            TrimKind::Slip => {
                let mut commands: Vec<Command> = items
                    .iter()
                    .map(|item| Command::SlipClip { item: *item, delta })
                    .collect();
                match commands.len() {
                    0 => None,
                    1 => commands.pop(),
                    _ => Some(Command::Batch { commands }),
                }
            }
            TrimKind::Slide => Some(Command::SlideClip {
                item: *items.first()?,
                delta,
            }),
            TrimKind::Roll => {
                let (left, right) = pair?;
                Some(Command::RollTrim { left, right, delta })
            }
        }
    }

    /// Each of `ids` with the copy that Duplicate would make of it: the
    /// document is asked, and its ids are handed out the same way when the
    /// command is made for real, so the pairs hold for the drop.
    fn copies_of(&self, ids: &[ItemId]) -> Vec<(ItemId, ItemId)> {
        let Ok(outcome) = concat_doc::commands::run(
            &self.document,
            &Command::DuplicateClips {
                items: ids.to_vec(),
            },
            concat_doc::Origin(0),
        ) else {
            return Vec::new();
        };
        let Some(copies) = outcome.applied.selection else {
            return Vec::new();
        };
        // The copies come in the order of their originals' starts, later
        // ids first among equal starts.
        let mut originals: Vec<(Tick, ItemId)> = ids
            .iter()
            .filter_map(|id| Some((doc_view::item(self.committed(), *id)?.start, *id)))
            .collect();
        originals.sort_by_key(|(start, id)| (*start, std::cmp::Reverse(*id)));
        originals.dedup_by_key(|(_, id)| *id);
        originals
            .into_iter()
            .zip(copies)
            .map(|((_, id), copy)| (id, copy))
            .collect()
    }

    /// The command that lands `moves` on a lane: over what is there, or,
    /// in push mode, shoving it ahead of them.
    fn landing_command(&self, moves: Vec<ClipMove>) -> Command {
        if self.push_mode {
            Command::MoveClipsPush { moves }
        } else {
            Command::MoveClipsOverwrite { moves }
        }
    }

    /// `moves` of the clips grabbed, made the moves of their copies, with
    /// the Duplicate that makes them in front.
    fn copy_command(&self, moves: Vec<ClipMove>, new_row: Option<bool>) -> Command {
        let ids: Vec<ItemId> = moves.iter().map(|wanted| wanted.item).collect();
        let pairs = self.copies_of(&ids);
        let moves = moves
            .into_iter()
            .filter_map(|wanted| {
                let copy = pairs.iter().find(|(id, _)| *id == wanted.item)?.1;
                Some(ClipMove {
                    item: copy,
                    ..wanted
                })
            })
            .collect();
        Command::Batch {
            commands: vec![
                Command::DuplicateClips { items: ids },
                match new_row {
                    Some(bottom) => Command::MoveClipsToNewTrack { moves, bottom },
                    None => self.landing_command(moves),
                },
            ],
        }
    }

    /// The echo as the document would be after `command`, by the
    /// document's own rules; the document as it is when they refuse it.
    fn preview_edit(&mut self, command: &Command) {
        let shown = doc_view::preview(&self.document, command)
            .unwrap_or_else(|| Doc::clone(&self.document));
        self.echo = Some(shown);
    }

    /// Notes that the press about to land is a retime grab; see
    /// `clip_pressed`.
    pub fn set_retime_press(&mut self, on: bool) {
        self.retime_press = on;
    }

    /// Notes that the press about to land is on a seam's strip; see
    /// `clip_pressed`.
    pub fn set_seam_press(&mut self, on: bool) {
        self.seam_press = on;
    }

    /// Cmd+R: the one selected clip goes into retime mode, or out of it. With
    /// several selected nothing happens. A clip with no steady speed - a
    /// speed curve, or no source - has nothing to pull and says so.
    pub fn toggle_retime(&mut self) {
        let Some(id) = self.sole_selection() else {
            return;
        };
        if self.retime.remove(&id) {
            return;
        }
        let steady = self
            .clip(&id)
            .is_some_and(|clip| doc_view::constant_speed(clip).is_some());
        if steady {
            self.retime.insert(id);
        } else {
            self.notify(&t("retime.notConstant"), false);
        }
    }

    /// How far a clip may grow before it meets a neighbour on its lane: after
    /// its end, and before its start, in seconds.
    fn retime_room(&self, id: &str) -> (f32, f32) {
        let Some(clip) = self.clip(id) else {
            return (0.0, 0.0);
        };
        let (start, end) = (doc_view::start_s(clip), doc_view::end_s(clip));
        let me = doc_view::parse::<ItemId>(id);
        let mut after = f64::INFINITY;
        let mut before = start;
        for (other_id, other) in doc_view::items(self.doc()) {
            if Some(other_id) == me || other.lane != clip.lane {
                continue;
            }
            let (from, to) = (doc_view::start_s(other), doc_view::end_s(other));
            if from >= end - 1e-6 {
                after = after.min(from - end);
            } else if to <= start + 1e-6 {
                before = before.min(start - to);
            }
        }
        // A lane with nothing after the clip lets it grow as far as it
        // would ever need to: sixteen times as long.
        let cap = (end - start) * 16.0;
        (after.min(cap) as f32, before.min(cap) as f32)
    }

    /// The edit that gives a clip its new pace, with its start moved when
    /// the head was the edge pulled: growing moves first, so the clip never
    /// overlaps what follows, and shrinking moves last.
    fn retime_command(
        &self,
        item: ItemId,
        speed: concat_doc::model::Speed,
        head: Option<(Tick, bool)>,
    ) -> Command {
        // The picture's own sound, and the clips linked with it that share
        // its place, take the same pace so what is seen and heard stay one.
        let mut commands = Vec::new();
        for target in std::iter::once(item).chain(self.retime_mates(item)) {
            let pace = Command::SetClipSpeed {
                item: target,
                speed,
                ripple: false,
            };
            let Some((start, growing)) = head else {
                commands.push(pace);
                continue;
            };
            let moved = Command::MoveClips {
                moves: vec![ClipMove {
                    item: target,
                    start,
                    lane: None,
                }],
            };
            if growing {
                commands.extend([moved, pace]);
            } else {
                commands.extend([pace, moved]);
            }
        }
        match commands.len() {
            1 => commands.remove(0),
            _ => Command::Batch { commands },
        }
    }

    /// The clips that go with `id` when its pace changes: those tied to it
    /// as its detached sound, or it to them, and its linked group, that
    /// start and end where it does and are not on a locked track.
    pub(super) fn retime_mates(&self, id: ItemId) -> Vec<ItemId> {
        let Some(clip) = doc_view::item(self.doc(), id) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for (other, c) in doc_view::items(self.doc()) {
            if other == id {
                continue;
            }
            let tied = c.link.as_ref().is_some_and(|link| link.to == id)
                || clip.link.as_ref().is_some_and(|link| link.to == other);
            let grouped = self.linked_selection && clip.group.is_some() && c.group == clip.group;
            if (tied || grouped)
                && c.start == clip.start
                && c.len == clip.len
                && !self.lane_locked(c.lane)
                && (matches!(self.kind(c), Kind::Video | Kind::Audio) || doc_view::is_compound(c))
            {
                found.push(other);
            }
        }
        found
    }

    /// The trim of each of `items` by `delta` seconds at `edge`, as one
    /// command: the clip's own trim for one, a batch for several. A
    /// magnetic lane closes up behind the edge.
    fn trim_command(&self, items: &[ItemId], edge: TrimEdge, delta: f32) -> Command {
        let delta = doc_view::dur(f64::from(delta));
        let trims: Vec<Command> = items
            .iter()
            .map(|item| Command::TrimClip {
                item: *item,
                edge,
                delta,
                ripple: self.prefs.magnetic
                    || self.trim_mode
                    || self.edit_tool == Some(EditTool::Ripple),
            })
            .collect();
        if let [only] = trims.as_slice() {
            only.clone()
        } else {
            Command::Batch { commands: trims }
        }
    }

    /// What every one of `items` can take of a trim of `wanted` seconds:
    /// the least any of them is able to, so their edges stay level. Each is
    /// tried alone on the document and its real change measured.
    fn shared_trim(&self, items: &[ItemId], edge: TrimEdge, wanted: f32) -> f32 {
        let mut least = wanted;
        for item in items {
            let command = self.trim_command(std::slice::from_ref(item), edge, wanted);
            let Some(after) = doc_view::preview(&self.document, &command) else {
                return 0.0;
            };
            let (Some(now), Some(then)) = (
                doc_view::item(&after, *item),
                doc_view::item(self.committed(), *item),
            ) else {
                return 0.0;
            };
            let got = match edge {
                TrimEdge::Head => now.offset - then.offset,
                TrimEdge::Tail => now.len.dur() - then.len.dur(),
            };
            let got = doc_view::dur_secs(got) as f32;
            if got.abs() < least.abs() {
                least = got;
            }
        }
        least
    }

    /// The pointer moved: the echo follows it.
    pub fn clip_dragged(&mut self, seconds: f32, pixels: f32) {
        let mut gesture = std::mem::replace(&mut self.gesture, Gesture::None);
        if let Gesture::Move { started, .. }
        | Gesture::Trim { started, .. }
        | Gesture::Retime { started, .. }
        | Gesture::TrimTool { started, .. } = &mut gesture
            && !*started
        {
            if in_dead_zone(seconds, pixels, self.lanes.seconds_per_pixel) {
                self.gesture = gesture;
                return;
            }
            *started = true;
        }
        if let Gesture::TrimTool {
            kind,
            items,
            pair,
            delta,
            started: true,
        } = &mut gesture
        {
            // Whole frames; a slip follows the pointer, so the footage goes
            // the other way in its own time.
            let fps = f64::from(self.frame_rate().round().max(1.0));
            let frames = (f64::from(seconds) * fps).round();
            let signed = if *kind == TrimKind::Slip {
                -frames
            } else {
                frames
            };
            *delta = TickDur::from_display_seconds(signed / fps).unwrap_or(TickDur::ZERO);
            if let Some(command) = Self::trim_tool_command(*kind, items, *pair, *delta) {
                self.preview_edit(&command);
            }
            self.gesture = gesture;
            return;
        }
        match &gesture {
            Gesture::Move {
                primary,
                origins,
                lanes,
                copy,
                ..
            } => {
                let copy = *copy;
                let Some(anchor) = origins.iter().find(|origin| &origin.clip == primary) else {
                    self.gesture = gesture;
                    return;
                };
                let threshold = 8.0 * self.lanes.seconds_per_pixel;
                // Where each clip was at the press, exactly: the echo
                // already holds the last move.
                let before: Vec<(ItemId, Item)> = origins
                    .iter()
                    .filter_map(|origin| {
                        let id = doc_view::parse::<ItemId>(&origin.clip)?;
                        Some((id, doc_view::item(self.committed(), id)?.clone()))
                    })
                    .collect();
                // Every moving clip's two edges, where the pointer would
                // put them, and the shift that lands the nearest on a target.
                let moving: Vec<&str> = origins.iter().map(|origin| origin.clip.as_str()).collect();
                let edges: Vec<f32> = before
                    .iter()
                    .flat_map(|(_, item)| {
                        let start = doc_view::start_s(item) as f32 + seconds;
                        [start, start + doc_view::len_s(item) as f32]
                    })
                    .collect();
                let shift = seconds + self.snap_shift(&edges, threshold, &moving);
                let landed: Vec<f32> = edges.iter().map(|edge| edge - seconds + shift).collect();
                self.snap_at = self.snap_line(&landed, &moving);
                let clip_top = row_top(lanes, anchor.row) + pixels;
                let stack: f32 = lanes.iter().sum();
                // Past the top or the bottom of every row: letting go
                // makes a row for the clip, and the edge lights up.
                // Halfway into a row that is not there yet, the way a move
                // halfway into the next row is a move into it.
                let first = lanes.first().copied().unwrap_or(0.0);
                let last = lanes.last().copied().unwrap_or(0.0);
                self.new_row = if clip_top < -first / 2.0 {
                    Some(false)
                } else if clip_top > stack - last / 2.0 {
                    Some(true)
                } else {
                    None
                };
                let rows = nearest_row(lanes, clip_top) - anchor.row;
                let count = doc_view::lanes(self.committed()).len() as i32;
                let starts: Vec<Tick> = before.iter().map(|(_, item)| item.start).collect();
                let landed_at = shifted_starts(&starts, doc_view::dur(f64::from(shift)));
                let moves: Vec<ClipMove> = before
                    .iter()
                    .zip(landed_at)
                    .map(|((id, item), start)| {
                        let row = (self.row_of_lane(item.lane) + rows).clamp(0, count - 1);
                        let lane = self
                            .row_track(row)
                            .filter(|lane| !self.lane_locked(*lane))
                            .unwrap_or(item.lane);
                        ClipMove {
                            item: *id,
                            start,
                            lane: Some(lane),
                        }
                    })
                    .collect();
                let ids: Vec<ItemId> = before.iter().map(|(id, _)| *id).collect();
                let command = if copy {
                    self.copy_command(moves, None)
                } else {
                    doc_view::sweep_strays(&self.document, self.landing_command(moves), &ids)
                };
                // The echo shows where the clips will land by the
                // document's own rule, or back where they started when it
                // would refuse the move.
                self.preview_edit(&command);
            }
            Gesture::Trim {
                clip,
                edge,
                start,
                duration,
                with,
                ..
            } => {
                let (id, edge) = (clip.clone(), *edge);
                let (start, duration) = (*start, *duration);
                let threshold = 8.0 * self.lanes.seconds_per_pixel;
                let Some(item) = doc_view::parse::<ItemId>(&id) else {
                    self.gesture = gesture;
                    return;
                };
                // The trim the release will make, previewed by the same
                // rules: it stops at the neighbours, at the ends of the
                // footage and at the shortest clip, and a magnetic one
                // moves what follows instead.
                let (trim_edge, delta) = if edge == Edge::Start {
                    let at = self.snapped(start + seconds, threshold, &id);
                    (TrimEdge::Head, at - start)
                } else {
                    let at = self.snapped(start + duration + seconds, threshold, &id);
                    (TrimEdge::Tail, at - (start + duration))
                };
                // Several clips pulled together: every one moves by what the
                // one with the least room can, so the edges stay level.
                let items: Vec<ItemId> = std::iter::once(item)
                    .chain(
                        with.iter()
                            .filter_map(|other| doc_view::parse::<ItemId>(other)),
                    )
                    .collect();
                let delta = if items.len() > 1 {
                    self.shared_trim(&items, trim_edge, delta)
                } else {
                    delta
                };
                let command = self.trim_command(&items, trim_edge, delta);
                self.preview_edit(&command);
                let edge_time = if edge == Edge::Start {
                    start + delta
                } else {
                    start + duration + delta
                };
                self.snap_at = self.snap_line(&[edge_time], &[id.as_str()]);
                // Trim follow: the playhead on the new first frame, or on
                // the new last frame - one frame inside the edge, since at
                // the edge itself the clip has already ended and the
                // monitor would show what comes after it.
                if self.prefs.trim_follow
                    && let Some(trimmed) = self.clip(&id)
                {
                    let (first, end) = (doc_view::start_s(trimmed), doc_view::end_s(trimmed));
                    if edge == Edge::Start {
                        self.seek(first as f32);
                    } else {
                        let frame = 1.0 / f64::from(self.frame_rate().max(1.0));
                        self.seek((end - frame).max(first) as f32);
                    }
                }
            }
            Gesture::Retime {
                clip,
                edge,
                start,
                duration,
                speed,
                room_after,
                room_before,
                ..
            } => {
                let (edge, start, duration, speed) = (*edge, *start, *duration, *speed);
                let (room_after, room_before) = (*room_after, *room_before);
                let Some(item) = doc_view::parse::<ItemId>(clip) else {
                    self.gesture = gesture;
                    return;
                };
                // The length the pointer asks for, held to the room there is
                // on the lane and to the shortest a clip may be; the pace
                // then follows, held to a sixteenth and sixteen times, and
                // the length is what that pace allows.
                let shortest = MIN_DURATION;
                let wanted = if edge == Edge::End {
                    duration + seconds
                } else {
                    duration - seconds
                };
                let room = if edge == Edge::End {
                    room_after
                } else {
                    room_before
                };
                let wanted = wanted.clamp(shortest, duration + room.max(0.0));
                let base = speed.display();
                let Some(pace) = concat_doc::commands::speed_from_decimal(
                    base * f64::from(duration) / f64::from(wanted),
                ) else {
                    self.gesture = gesture;
                    return;
                };
                let landed = (f64::from(duration) * base / pace.display()) as f32;
                let head = (edge == Edge::Start).then(|| {
                    (
                        doc_view::tick(f64::from(start + duration - landed).max(0.0)),
                        landed >= duration,
                    )
                });
                let command = self.retime_command(item, pace, head);
                self.preview_edit(&command);
                let edge_time = if edge == Edge::End {
                    start + landed
                } else {
                    start + duration - landed
                };
                self.snap_at = self.snap_line(&[edge_time], &[clip.as_str()]);
            }
            Gesture::TransitionResize {
                clip,
                original_duration,
            } => {
                let id = clip.clone();
                let original_duration = *original_duration;
                if let Some(clip_ref) = self.clip(&id).cloned() {
                    let wanted = f64::from((original_duration + seconds).max(0.0));
                    if let Some(duration) = self.transition_duration(&clip_ref, wanted) {
                        self.echo_edit(&id, |echo_clip| {
                            if let Some(cut) = echo_clip.cut_in.as_mut() {
                                cut.len = doc_view::len(duration);
                            }
                        });
                    }
                }
            }
            // A stage gesture is the monitor's; the lanes have nothing to
            // add to it.
            Gesture::None
            | Gesture::StageMove { .. }
            | Gesture::StageScale { .. }
            | Gesture::StageRotate { .. }
            | Gesture::StageStretch { .. }
            | Gesture::StageHandle { .. }
            | Gesture::TrimTool { .. }
            | Gesture::TextWidth { .. }
            | Gesture::TextHeight { .. }
            | Gesture::StageMask { .. }
            | Gesture::StageEffect { .. }
            | Gesture::Paint { .. } => {}
        }
        self.gesture = gesture;
    }

    /// The pointer let go: the whole gesture becomes one command.
    pub fn clip_released(&mut self) {
        self.snap_at = None;
        let new_row = self.new_row.take();
        let gesture = std::mem::replace(&mut self.gesture, Gesture::None);
        let Some(echo) = self.echo.take() else {
            return;
        };
        match gesture {
            Gesture::Move {
                origins,
                started,
                copy,
                ..
            } => {
                // Option held: the drop lays copies and leaves the clips
                // grabbed where they were. The echo already holds the
                // copies, under the ids the real command will give them.
                if copy {
                    if !started {
                        return;
                    }
                    let ids: Vec<ItemId> = origins
                        .iter()
                        .filter_map(|origin| doc_view::parse::<ItemId>(&origin.clip))
                        .collect();
                    let moves: Vec<ClipMove> = self
                        .copies_of(&ids)
                        .into_iter()
                        .filter_map(|(_, copy)| {
                            let after = doc_view::item(&echo, copy)?;
                            Some(ClipMove {
                                item: copy,
                                start: after.start,
                                lane: Some(after.lane),
                            })
                        })
                        .collect();
                    // The moves name the copies; the pairs above name the
                    // originals, so it is rebuilt through the originals.
                    let by_original: Vec<ClipMove> = self
                        .copies_of(&ids)
                        .into_iter()
                        .zip(moves)
                        .map(|((id, _), wanted)| ClipMove { item: id, ..wanted })
                        .collect();
                    let command = self.copy_command(by_original, new_row);
                    self.apply(command);
                    return;
                }
                let moves: Vec<ClipMove> = origins
                    .iter()
                    .filter_map(|origin| {
                        let id = doc_view::parse::<ItemId>(&origin.clip)?;
                        let after = doc_view::item(&echo, id)?;
                        Some(ClipMove {
                            item: id,
                            start: after.start,
                            lane: Some(after.lane),
                        })
                    })
                    .collect();
                // A press and a release with no drag between them is a
                // click: nothing moved, and a MoveClips of the clips onto
                // their own places is still an undo step and still a pass
                // through the rules, which can put a clip elsewhere.
                // https://github.com/jub0t/Concat/issues/247
                if let Some(bottom) = new_row
                    && started
                {
                    // Let go past the rows: the clips take a row of their
                    // own there, at the times the drag had them.
                    self.apply(Command::MoveClipsToNewTrack { moves, bottom });
                } else if moved_any(&moves, |id| doc_view::item(self.committed(), id)) {
                    let ids: Vec<ItemId> = moves.iter().map(|wanted| wanted.item).collect();
                    let command =
                        doc_view::sweep_strays(&self.document, self.landing_command(moves), &ids);
                    self.apply(command);
                }
            }
            Gesture::Trim {
                clip, edge, with, ..
            } => {
                let Some(id) = doc_view::parse::<ItemId>(&clip) else {
                    return;
                };
                let (Some(after), Some(before)) = (
                    doc_view::item(&echo, id),
                    doc_view::item(self.committed(), id),
                ) else {
                    return;
                };
                // The window moves with a head trim whatever closes up
                // behind it; a tail trim is the length alone.
                let delta = match edge {
                    Edge::Start => after.offset - before.offset,
                    Edge::End => after.len.dur() - before.len.dur(),
                };
                if delta != TickDur::ZERO {
                    let items: Vec<ItemId> = std::iter::once(id)
                        .chain(
                            with.iter()
                                .filter_map(|other| doc_view::parse::<ItemId>(other)),
                        )
                        .collect();
                    let trims: Vec<Command> = items
                        .iter()
                        .map(|item| Command::TrimClip {
                            item: *item,
                            edge: match edge {
                                Edge::Start => TrimEdge::Head,
                                Edge::End => TrimEdge::Tail,
                            },
                            delta,
                            // Magnetic: the lane closes behind the edge.
                            // https://github.com/jub0t/Concat/issues/106
                            ripple: self.prefs.magnetic
                                || self.trim_mode
                                || self.edit_tool == Some(EditTool::Ripple),
                        })
                        .collect();
                    let command = if let [only] = trims.as_slice() {
                        only.clone()
                    } else {
                        Command::Batch { commands: trims }
                    };
                    let command = doc_view::sweep_strays(&self.document, command, &items);
                    self.apply(command);
                    // Trim follow: a magnetic head trim slides the clip back
                    // into the gap, and the playhead goes with its first
                    // frame.
                    if self.prefs.trim_follow
                        && edge == Edge::Start
                        && let Some(start) = self.clip(&clip).map(doc_view::start_s)
                    {
                        self.seek(start as f32);
                    }
                }
            }
            Gesture::Retime { clip, edge, .. } => {
                let Some(id) = doc_view::parse::<ItemId>(&clip) else {
                    return;
                };
                let (Some(after), Some(before)) = (
                    doc_view::item(&echo, id),
                    doc_view::item(self.committed(), id),
                ) else {
                    return;
                };
                let (Some(pace), Some(was)) = (
                    doc_view::constant_speed(after),
                    doc_view::constant_speed(before),
                ) else {
                    return;
                };
                if pace != was {
                    let head = (edge == Edge::Start).then(|| {
                        (
                            after.start,
                            doc_view::len_s(after) >= doc_view::len_s(before),
                        )
                    });
                    let command = self.retime_command(id, pace, head);
                    self.apply(command);
                }
            }
            Gesture::TransitionResize {
                clip,
                original_duration,
            } => {
                let Some(after) = doc_view::item_by(&echo, &clip) else {
                    return;
                };
                let new_duration = after
                    .cut_in
                    .as_ref()
                    .map_or(0.0, |cut| doc_view::len_secs(cut.len));
                if (new_duration - f64::from(original_duration)).abs() > 1e-4 {
                    self.set_clip_transition_duration(&clip, new_duration);
                }
            }
            Gesture::TrimTool {
                kind,
                items,
                pair,
                delta,
                started,
            } => {
                if started
                    && delta != TickDur::ZERO
                    && let Some(command) = Self::trim_tool_command(kind, &items, pair, delta)
                {
                    self.apply(command);
                }
            }
            Gesture::None => {}
            // Not a lane gesture: hand it back untouched, echo and all.
            other @ (Gesture::StageMove { .. }
            | Gesture::StageScale { .. }
            | Gesture::StageRotate { .. }
            | Gesture::StageStretch { .. }
            | Gesture::StageHandle { .. }
            | Gesture::TextWidth { .. }
            | Gesture::TextHeight { .. }
            | Gesture::StageMask { .. }
            | Gesture::StageEffect { .. }
            | Gesture::Paint { .. }) => {
                self.echo = Some(echo);
                self.gesture = other;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{in_dead_zone, shifted_starts};
    use crate::doc_view::{dur, tick};

    #[test]
    fn a_wobbling_click_is_not_a_drag() {
        let spp = 0.25;
        assert!(in_dead_zone(3.0 * spp, -3.0, spp));
        assert!(!in_dead_zone(4.0 * spp, 0.0, spp));
        assert!(!in_dead_zone(0.0, 4.0, spp));
    }

    #[test]
    fn a_group_keeps_its_shape_against_the_start() {
        let starts = [tick(1.0), tick(3.0)];
        assert_eq!(
            shifted_starts(&starts, dur(2.0)),
            vec![tick(3.0), tick(5.0)]
        );
        assert_eq!(
            shifted_starts(&starts, dur(-4.0)),
            vec![tick(0.0), tick(2.0)]
        );
    }
}
