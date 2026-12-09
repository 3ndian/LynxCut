// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! Placing clips, dragging them, trimming, cutting, copying, joining and
//! taking them away, and a video's sound.

use std::collections::{BTreeMap, BTreeSet};

use crate::id::TypedId;
use crate::model::{
    Content, Effect, Enhanced, Entry, Frame, Item, ItemId, LaneId, Link, LinkKind, Media, MediaCut,
    MediaId, MediaKind, Nest, Picture, Sequence, ShapeStyle, Sound, Take, TimeMap, Title,
};
use crate::time::{Tick, TickDur, TickLen};

use super::place::{Stack, is_free, lanes};
use super::speed::{window_limits, with_in_point};
use super::{
    ClipMove, CommandError, Ed, Edge, FREEZE_LEN, MIN_LEN, MIN_TRANSITION, STILL_LEN, TITLE_LEN,
    TRANSITION_LEN, first_line, refuse,
};

fn floor_zero(t: Tick) -> Tick {
    t.max(Tick::ZERO)
}

/// How long a clip of a file lasts when placed.
fn length_of(file: &Media) -> TickLen {
    match (&file.kind, file.length) {
        (MediaKind::Video | MediaKind::Audio, Some(length)) => length,
        _ => STILL_LEN,
    }
}

impl Ed<'_> {
    fn media(&self, id: MediaId) -> Result<std::sync::Arc<Media>, CommandError> {
        self.d.media.get(id).cloned().ok_or(CommandError::Gone {
            what: "file",
            id: id.any(),
        })
    }

    /// A clip of the whole of a file, not yet placed.
    fn cut(&self, media: MediaId, lane: LaneId, start: Tick) -> Result<Item, CommandError> {
        let file = self.media(media)?;
        let mut item = Item::new(
            lane,
            start,
            length_of(&file),
            Content::Media(MediaCut::whole(media)),
        );
        item.name.clone_from(&file.name);
        Ok(item)
    }

    /// `addClip`.
    pub(crate) fn add_clip(
        &mut self,
        media: MediaId,
        lane: LaneId,
        start: Tick,
        ripple: bool,
    ) -> Result<ItemId, CommandError> {
        let sequence = self.sequence_of(lane)?;
        let start = floor_zero(start);
        let mut item = self.cut(media, lane, start)?;
        if !is_free(self.d, lane, start, item.len, &[]) {
            if ripple {
                self.ripple(lane, start, item.len.dur(), true, &[])?;
            }
            if !is_free(self.d, lane, start, item.len, &[]) {
                item.lane = self.new_lane(sequence, Stack::Above(lane))?;
            }
        }
        self.insert_item(item)
    }

    /// `addClipOnNewLane`.
    pub(crate) fn add_clip_on_new_lane(
        &mut self,
        media: &[MediaId],
        above: Option<LaneId>,
        start: Tick,
    ) -> Result<ItemId, CommandError> {
        let sequence = match above {
            Some(lane) => self.sequence_of(lane)?,
            None => self.showing()?,
        };
        let mut at = floor_zero(start);
        let lane = self.new_lane(sequence, above.map_or(Stack::Bottom, Stack::Above))?;
        let mut last = None;
        for file in media {
            let item = self.cut(*file, lane, at)?;
            at = at + item.len;
            last = Some(self.insert_item(item)?);
        }
        last.ok_or_else(|| CommandError::Refused("There is nothing to place.".to_owned()))
    }

    /// `addClipAtFirstFree`.
    pub(crate) fn add_clip_first_free(
        &mut self,
        media: MediaId,
        start: Tick,
    ) -> Result<ItemId, CommandError> {
        let sequence = self.showing()?;
        let start = floor_zero(start);
        let len = length_of(&*self.media(media)?);
        let lane = self.first_free(sequence, start, len)?;
        let item = self.cut(media, lane, start)?;
        self.insert_item(item)
    }

    /// `addClipsInSequence`.
    pub(crate) fn add_clips_in_sequence(
        &mut self,
        media: &[MediaId],
        start: Tick,
        lane: Option<LaneId>,
        ripple: bool,
    ) -> Result<(), CommandError> {
        let mut at = floor_zero(start);
        let mut made = Vec::new();
        match lane {
            Some(lane) => {
                for file in media {
                    let id = self.add_clip(*file, lane, at, ripple)?;
                    let item = self.item(id)?;
                    at = item.start + item.len;
                    made.push(id);
                }
            }
            None => {
                let sequence = self.showing()?;
                let mut total = TickDur::ZERO;
                for file in media {
                    total = total + length_of(&*self.media(*file)?).dur();
                }
                let Some(total) = total.to_len() else {
                    return Ok(());
                };
                let lane = self.first_free(sequence, at, total)?;
                for file in media {
                    let item = self.cut(*file, lane, at)?;
                    at += item.len;
                    made.push(self.insert_item(item)?);
                }
            }
        }
        self.out.created = made.first().map(|id| id.any());
        self.out.selection = Some(made);
        Ok(())
    }

    /// `addTextClip`.
    pub(crate) fn add_title(
        &mut self,
        start: Tick,
        len: Option<TickLen>,
        lane: Option<LaneId>,
        above: bool,
        offset_y: Option<f64>,
        title: Option<&Title>,
    ) -> Result<ItemId, CommandError> {
        let start = floor_zero(start);
        let len = len.unwrap_or(TITLE_LEN);
        let title = title.cloned().unwrap_or_default();
        let lane = self.lane_for(lane, above, start, len)?;
        let name = first_line(&title.content);
        let mut item = Item::new(lane, start, len, Content::Title(title));
        item.name = name;
        if let Some(y) = offset_y.filter(|y| y.is_finite()) {
            item.picture.offset_y.value = y.clamp(-3.0, 3.0);
        }
        self.insert_item(item)
    }

    /// `addShapeClip`.
    pub(crate) fn add_shape(
        &mut self,
        start: Tick,
        len: Option<TickLen>,
        name: &str,
        style: Option<&ShapeStyle>,
        lane: Option<LaneId>,
        above: bool,
    ) -> Result<ItemId, CommandError> {
        let start = floor_zero(start);
        let len = len.unwrap_or(TITLE_LEN);
        let lane = self.lane_for(lane, above, start, len)?;
        let mut item = Item::new(
            lane,
            start,
            len,
            Content::Shape(style.cloned().unwrap_or_default()),
        );
        item.name = name.to_owned();
        self.insert_item(item)
    }

    /// `addLayerClip`.
    pub(crate) fn add_layer(
        &mut self,
        start: Tick,
        len: Option<TickLen>,
        package: &str,
        name: &str,
        sound: bool,
        lane: Option<LaneId>,
    ) -> Result<ItemId, CommandError> {
        let start = floor_zero(start);
        let len = len.unwrap_or(TITLE_LEN);
        let lane = self.lane_for(lane, true, start, len)?;
        let effect = Effect::new(self.mint()?, package);
        let content = if sound {
            Content::SoundLayer
        } else {
            Content::Layer
        };
        let mut item = Item::new(lane, start, len, content);
        item.name = name.to_owned();
        if sound {
            item.filters.push(Entry::Known(effect));
        } else {
            item.effects.push(Entry::Known(effect));
        }
        self.insert_item(item)
    }

    /// `addTransitionClip`.
    pub(crate) fn add_transition(
        &mut self,
        start: Tick,
        len: Option<TickLen>,
        package: &str,
        name: &str,
        lane: Option<LaneId>,
    ) -> Result<ItemId, CommandError> {
        let start = floor_zero(start);
        let len = len.unwrap_or(TRANSITION_LEN).max(MIN_TRANSITION);
        let lane = self.lane_for(lane, true, start, len)?;
        let effect = Effect::new(self.mint()?, package);
        let mut item = Item::new(lane, start, len, Content::Transition(effect));
        item.name = name.to_owned();
        self.insert_item(item)
    }

    /// `moveClips`: each clip to its place; one that would land on
    /// another goes to the first lane above that is free there, or a new
    /// one on top.
    pub(crate) fn move_clips(&mut self, moves: &[ClipMove]) -> Result<(), CommandError> {
        let mut moved = Vec::new();
        for step in moves {
            let Some(item) = self.d.items.get(step.item).cloned() else {
                continue;
            };
            let home = self.sequence_of(item.lane)?;
            let lane = step
                .lane
                .filter(|lane| self.d.lanes.get(*lane).is_some_and(|l| l.sequence == home))
                .unwrap_or(item.lane);
            let start = floor_zero(step.start);
            self.update(step.item, |item| {
                item.lane = lane;
                item.start = start;
            })?;
            moved.push(step.item);
        }
        for id in moved {
            let item = self.item(id)?;
            if !is_free(self.d, item.lane, item.start, item.len, &[id]) {
                let lane = self.free_from(item.lane, item.start, item.len, &[id])?;
                self.update(id, |item| item.lane = lane)?;
            }
        }
        Ok(())
    }

    /// `moveClipsOverwrite`: each clip to its place, over whatever is
    /// there; the clips moved together never cut one another.
    pub(crate) fn move_clips_overwrite(&mut self, moves: &[ClipMove]) -> Result<(), CommandError> {
        let moving: Vec<ItemId> = moves.iter().map(|step| step.item).collect();
        let mut landing = Vec::new();
        for step in moves {
            let Some(item) = self.d.items.get(step.item).cloned() else {
                continue;
            };
            let home = self.sequence_of(item.lane)?;
            let lane = step
                .lane
                .filter(|lane| self.d.lanes.get(*lane).is_some_and(|l| l.sequence == home))
                .unwrap_or(item.lane);
            landing.push((step.item, lane, floor_zero(step.start), item.len));
        }
        for (_, lane, start, len) in &landing {
            self.clear_span(*lane, *start, *start + *len, &moving)?;
        }
        for (id, lane, start, _) in landing {
            self.update(id, |item| {
                item.lane = lane;
                item.start = start;
            })?;
        }
        Ok(())
    }

    /// `moveClipsPush`: each clip to its place, and what is in the way is
    /// shoved ahead of it instead of cut: clips from the landing on go
    /// later, one lying over the landing's start goes earlier. Nothing is
    /// lost. Earlier clips are packed at the start of the timeline at the
    /// tightest, and the landing is held back to leave them room.
    pub(crate) fn move_clips_push(&mut self, moves: &[ClipMove]) -> Result<(), CommandError> {
        let moving: Vec<ItemId> = moves.iter().map(|step| step.item).collect();
        for step in moves {
            let Some(item) = self.d.items.get(step.item).cloned() else {
                continue;
            };
            let home = self.sequence_of(item.lane)?;
            let lane = step
                .lane
                .filter(|lane| self.d.lanes.get(*lane).is_some_and(|l| l.sequence == home))
                .unwrap_or(item.lane);
            let len = item.len.get();
            let others: Vec<(ItemId, i64, i64)> = self
                .d
                .items
                .index()
                .on_lane(lane)
                .filter(|(id, _, _)| !moving.contains(id))
                .map(|(id, from, to)| (id, from.get(), to.get()))
                .collect();
            let mut start = floor_zero(step.start).get();
            // Clips lying over the start, or before it, give way backwards.
            let back = |start: i64| -> (Vec<(ItemId, i64)>, i64) {
                let mut moved = Vec::new();
                let mut edge = start;
                for (id, from, to) in others.iter().rev().filter(|(_, from, _)| *from < start) {
                    if *to <= edge {
                        break;
                    }
                    edge -= to - from;
                    moved.push((*id, edge));
                }
                (moved, edge)
            };
            let (_, edge) = back(start);
            if edge < 0 {
                start -= edge;
            }
            let (mut shifts, _) = back(start);
            let mut cur = start + len;
            for (id, from, to) in others.iter().filter(|(_, from, _)| *from >= start) {
                if *from < cur {
                    shifts.push((*id, cur));
                    cur += to - from;
                } else {
                    cur = *to;
                }
            }
            for (id, at) in shifts {
                self.update(id, |item| item.start = Tick::new(at))?;
            }
            self.update(step.item, |item| {
                item.lane = lane;
                item.start = Tick::new(start);
            })?;
        }
        Ok(())
    }

    /// `addClipsOverwrite`.
    pub(crate) fn add_clips_overwrite(
        &mut self,
        media: &[MediaId],
        lane: LaneId,
        start: Tick,
    ) -> Result<ItemId, CommandError> {
        self.sequence_of(lane)?;
        let mut at = floor_zero(start);
        let mut last = None;
        for file in media {
            let item = self.cut(*file, lane, at)?;
            let end = at + item.len;
            self.clear_span(lane, at, end, &[])?;
            last = Some(self.insert_item(item)?);
            at = end;
        }
        last.ok_or_else(|| CommandError::Refused("There is nothing to place.".to_owned()))
    }

    /// `addClipsInsert`: cuts a clip lying over `start` in two there,
    /// pushes everything from `start` on later by the files' total length,
    /// then lays the files end to end in the gap.
    pub(crate) fn add_clips_insert(
        &mut self,
        media: &[MediaId],
        lane: LaneId,
        start: Tick,
    ) -> Result<ItemId, CommandError> {
        self.sequence_of(lane)?;
        let at = floor_zero(start);
        let mut items = Vec::new();
        let mut end = at;
        for file in media {
            let mut item = self.cut(*file, lane, end)?;
            item.start = end;
            end = end + item.len;
            items.push(item);
        }
        if items.is_empty() {
            return Err(CommandError::Refused(
                "There is nothing to place.".to_owned(),
            ));
        }
        let over: Vec<ItemId> = self
            .d
            .items
            .index()
            .on_lane(lane)
            .filter(|(_, s, e)| *s < at && *e > at)
            .map(|(id, _, _)| id)
            .collect();
        for id in over {
            self.split_one(id, at, TickDur::ZERO)?;
        }
        self.ripple(lane, at, end - at, true, &[])?;
        let mut last = None;
        for item in items {
            last = Some(self.insert_item(item)?);
        }
        last.ok_or_else(|| CommandError::Refused("There is nothing to place.".to_owned()))
    }

    /// Takes a span of a lane away from what is on it: a clip inside the
    /// span goes, one over an edge is cut back to the span, and one that
    /// holds the whole span is cut in two with the span's part gone. What
    /// `except` names is left as it is.
    pub(crate) fn clear_span(
        &mut self,
        lane: LaneId,
        from: Tick,
        to: Tick,
        except: &[ItemId],
    ) -> Result<(), CommandError> {
        let hits: Vec<ItemId> = self
            .d
            .items
            .index()
            .overlapping(lane, from, to)
            .into_iter()
            .filter(|(id, _, _)| !except.contains(id))
            .map(|(id, _, _)| id)
            .collect();
        for id in hits {
            let Some(item) = self.d.items.get(id).cloned() else {
                continue;
            };
            let end = item.start + item.len;
            if end > to {
                self.split_one(id, to, TickDur::ZERO)?;
            }
            let middle = if item.start < from {
                match self.split_one(id, from, TickDur::ZERO)? {
                    Some(tail) => tail,
                    None => continue,
                }
            } else {
                id
            };
            self.remove_clips(&[middle], false)?;
        }
        Ok(())
    }

    /// `moveClipsToNewTrack`.
    pub(crate) fn move_to_new_lane(
        &mut self,
        moves: &[ClipMove],
        bottom: bool,
    ) -> Result<(), CommandError> {
        let mut home = None;
        let mut landing: Vec<(ItemId, Tick, Tick)> = Vec::new();
        for step in moves {
            let Some(item) = self.d.items.get(step.item).cloned() else {
                continue;
            };
            let sequence = self.sequence_of(item.lane)?;
            if *home.get_or_insert(sequence) != sequence {
                continue;
            }
            let start = floor_zero(step.start);
            let end = start + item.len;
            if landing.iter().any(|(_, s, e)| start < *e && *s < end) {
                continue;
            }
            landing.push((step.item, start, end));
        }
        let Some(sequence) = home.filter(|_| !landing.is_empty()) else {
            return Ok(());
        };
        let lane = self.new_lane(sequence, if bottom { Stack::Bottom } else { Stack::Top })?;
        for (id, start, _) in landing {
            self.update(id, |item| {
                item.lane = lane;
                item.start = start;
            })?;
        }
        self.out.created = Some(lane.any());
        Ok(())
    }

    /// `trimClip`.
    pub(crate) fn trim(
        &mut self,
        id: ItemId,
        edge: Edge,
        delta: TickDur,
        ripple: bool,
    ) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let floor = MIN_LEN.min(item.len).dur();
        let (low, high) = window_limits(self.d, &item);
        let end = item.start + item.len;
        let window_end = item.offset + item.len;
        let neighbours: Vec<(ItemId, Tick, Tick)> =
            self.d.items.index().on_lane(item.lane).collect();
        match edge {
            Edge::Tail => {
                let mut change = delta;
                // Not shorter than the floor.
                change = change.max(floor - item.len.dur());
                if let Some(high) = high {
                    change = change.min(high - window_end);
                }
                if !ripple {
                    let next = neighbours
                        .iter()
                        .filter(|(other, start, _)| *other != id && *start >= end)
                        .map(|(_, start, _)| *start)
                        .min();
                    if let Some(next) = next {
                        change = change.min(next - end);
                    }
                }
                let Some(len) = (item.len.dur() + change).to_len() else {
                    return Ok(());
                };
                if change == TickDur::ZERO {
                    return Ok(());
                }
                self.update(id, |item| item.len = len)?;
                if ripple {
                    self.ripple(item.lane, end, change, true, &[id])?;
                }
            }
            Edge::Head => {
                let mut shift = delta;
                shift = shift.min(item.len.dur() - floor);
                if let Some(low) = low {
                    shift = shift.max(low - item.offset);
                }
                if !ripple {
                    shift = shift.max(Tick::ZERO - item.start);
                    let previous = neighbours
                        .iter()
                        .filter(|(other, _, e)| *other != id && *e <= item.start)
                        .map(|(_, _, e)| *e)
                        .max();
                    if let Some(previous) = previous {
                        shift = shift.max(previous - item.start);
                    }
                }
                if shift == TickDur::ZERO {
                    return Ok(());
                }
                let Some(len) = (item.len.dur() - shift).to_len() else {
                    return Ok(());
                };
                self.update(id, |item| {
                    item.offset += shift;
                    item.len = len;
                    if !ripple {
                        item.start += shift;
                    }
                })?;
                if ripple {
                    self.ripple(item.lane, end, -shift, true, &[id])?;
                }
            }
        }
        Ok(())
    }

    /// `slipClip`.
    pub(crate) fn slip(&mut self, id: ItemId, delta: TickDur) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let (low, high) = window_limits(self.d, &item);
        let mut change = delta;
        if let Some(low) = low {
            change = change.max(low - item.offset);
        }
        if let Some(high) = high {
            change = change.min(high - (item.offset + item.len));
        }
        if change == TickDur::ZERO {
            return Ok(());
        }
        self.update(id, |item| item.offset += change)
    }

    /// `rollTrim`.
    pub(crate) fn roll(
        &mut self,
        left: ItemId,
        right: ItemId,
        delta: TickDur,
    ) -> Result<(), CommandError> {
        let (Some(a), Some(b)) = (
            self.d.items.get(left).cloned(),
            self.d.items.get(right).cloned(),
        ) else {
            return Ok(());
        };
        if a.lane != b.lane || a.start + a.len != b.start {
            return Ok(());
        }
        let (_, a_high) = window_limits(self.d, &a);
        let (b_low, _) = window_limits(self.d, &b);
        let mut change = delta;
        change = change.max(MIN_LEN.min(a.len).dur() - a.len.dur());
        change = change.min(b.len.dur() - MIN_LEN.min(b.len).dur());
        if let Some(high) = a_high {
            change = change.min(high - (a.offset + a.len));
        }
        if let Some(low) = b_low {
            change = change.max(low - b.offset);
        }
        if change == TickDur::ZERO {
            return Ok(());
        }
        let (Some(a_len), Some(b_len)) = (
            (a.len.dur() + change).to_len(),
            (b.len.dur() - change).to_len(),
        ) else {
            return Ok(());
        };
        self.update(left, |item| item.len = a_len)?;
        self.update(right, |item| {
            item.offset += change;
            item.len = b_len;
            item.start += change;
        })
    }

    /// `slideClip`.
    pub(crate) fn slide(&mut self, id: ItemId, delta: TickDur) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let end = item.start + item.len;
        let around: Vec<(ItemId, Tick, Tick)> = self.d.items.index().on_lane(item.lane).collect();
        let before = around
            .iter()
            .find(|(other, _, e)| *other != id && *e == item.start)
            .map(|(other, _, _)| *other);
        let after = around
            .iter()
            .find(|(other, s, _)| *other != id && *s == end)
            .map(|(other, _, _)| *other);
        let before = before.and_then(|b| self.d.items.get(b).cloned().map(|i| (b, i)));
        let after = after.and_then(|a| self.d.items.get(a).cloned().map(|i| (a, i)));
        let mut change = delta;
        match &before {
            Some((_, b)) => {
                change = change.max(MIN_LEN.min(b.len).dur() - b.len.dur());
                if let (_, Some(high)) = window_limits(self.d, b) {
                    change = change.min(high - (b.offset + b.len));
                }
            }
            None => {
                // Not touching what is before it: it can slide back as far
                // as the clip before it ends, or the start of the timeline.
                let floor = around
                    .iter()
                    .filter(|(other, _, e)| *other != id && *e <= item.start)
                    .map(|(_, _, e)| *e)
                    .max()
                    .unwrap_or(Tick::ZERO)
                    .max(Tick::ZERO);
                change = change.max(floor - item.start);
            }
        }
        if let Some((_, a)) = &after {
            change = change.min(a.len.dur() - MIN_LEN.min(a.len).dur());
            if let (Some(low), _) = window_limits(self.d, a) {
                change = change.max(low - a.offset);
            }
        }
        if after.is_none() {
            // Not touching what is after it: as far as that clip starts.
            if let Some(ceiling) = around
                .iter()
                .filter(|(other, s, _)| *other != id && *s >= end)
                .map(|(_, s, _)| *s)
                .min()
            {
                change = change.min(ceiling - end);
            }
        }
        // With nothing after it at all, the clip is free to run on.
        if change == TickDur::ZERO {
            return Ok(());
        }
        if let Some((b, clip)) = &before {
            let Some(len) = (clip.len.dur() + change).to_len() else {
                return Ok(());
            };
            self.update(*b, |item| item.len = len)?;
        }
        if let Some((a, clip)) = &after {
            let Some(len) = (clip.len.dur() - change).to_len() else {
                return Ok(());
            };
            self.update(*a, |item| {
                item.offset += change;
                item.len = len;
                item.start += change;
            })?;
        }
        self.update(id, |item| item.start += change)
    }

    /// The group the tails of clips of `group` cut at `at` belong to: made
    /// on the first cut and the same for every other clip of the group cut
    /// at that instant, so a linked set stays linked on the far side of a cut.
    fn tail_group(&mut self, group: u32, at: Tick) -> u32 {
        if let Some((_, _, made)) = self
            .tail_groups
            .iter()
            .find(|(from, when, _)| *from == group && *when == at)
        {
            return *made;
        }
        let taken = self
            .d
            .items
            .iter()
            .filter_map(|(_, item)| item.group)
            .chain(self.tail_groups.iter().map(|(_, _, made)| *made))
            .max()
            .unwrap_or(0);
        let made = taken + 1;
        self.tail_groups.push((group, at, made));
        made
    }

    /// Cuts one item in two at a timeline tick strictly inside it, and
    /// gives the tail's id.
    pub(crate) fn split_one(
        &mut self,
        id: ItemId,
        at: Tick,
        margin: TickDur,
    ) -> Result<Option<ItemId>, CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(None);
        };
        let end = item.start + item.len;
        if at <= item.start + margin || at >= end - margin || at <= item.start || at >= end {
            return Ok(None);
        }
        let (Some(head), Some(tail)) = ((at - item.start).to_len(), (end - at).to_len()) else {
            return Ok(None);
        };
        let cut = item.offset + head;
        let mut copy = self.copy_of(&item)?;
        copy.start = at;
        copy.offset = cut;
        copy.len = tail;
        copy.cut_in = None;
        copy.group = item.group.map(|group| self.tail_group(group, at));
        copy.sound.fade_in = TickDur::ZERO;
        copy.picture.motion.enter = None;
        copy.markers
            .retain(|m| m.known().is_none_or(|m| m.at >= cut));
        self.update(id, |item| {
            item.len = head;
            item.sound.fade_out = TickDur::ZERO;
            item.picture.motion.exit = None;
            item.markers
                .retain(|m| m.known().is_none_or(|m| m.at < cut));
        })?;
        Ok(Some(self.insert_item(copy)?))
    }

    /// `splitClips`.
    pub(crate) fn split_clips(&mut self, items: &[ItemId], at: Tick) -> Result<(), CommandError> {
        let mut first = None;
        for id in items {
            if let Some(tail) = self.split_one(*id, at, MIN_LEN.dur())? {
                first.get_or_insert(tail);
            }
        }
        if let Some(tail) = first {
            self.out.created = Some(tail.any());
        }
        Ok(())
    }

    /// `duplicateClips`.
    pub(crate) fn duplicate(&mut self, items: &[ItemId]) -> Result<(), CommandError> {
        let mut known: Vec<(ItemId, std::sync::Arc<Item>)> = items
            .iter()
            .filter_map(|id| self.d.items.get(*id).cloned().map(|item| (*id, item)))
            .collect();
        known.sort_by_key(|(id, item)| (std::cmp::Reverse(item.start), *id));
        known.dedup_by_key(|(id, _)| *id);
        let mut copies = Vec::new();
        let mut regrouped: Vec<(u32, u32)> = Vec::new();
        for (_, item) in &known {
            let mut copy = self.copy_of(item)?;
            copy.cut_in = None;
            copy.link = None;
            // The copies of a linked set are a linked set of their own.
            if let Some(group) = item.group {
                let made = match regrouped.iter().find(|(from, _)| *from == group) {
                    Some((_, made)) => *made,
                    None => {
                        let made = self.tail_group(group, Tick::ZERO);
                        regrouped.push((group, made));
                        made
                    }
                };
                copy.group = Some(made);
            }
            copy.start =
                super::place::gap_from(self.d, item.lane, item.start + item.len, item.len, &[]);
            copies.push(self.insert_item(copy)?);
        }
        self.out.created = copies.last().map(|id| id.any());
        copies.reverse();
        self.out.selection = Some(copies);
        Ok(())
    }

    /// `removeClips`.
    pub(crate) fn remove_clips(
        &mut self,
        items: &[ItemId],
        ripple: bool,
    ) -> Result<(), CommandError> {
        let sequences = self.sequences_of(items);
        let mut spans: BTreeMap<LaneId, Vec<(Tick, TickDur)>> = BTreeMap::new();
        let mut gone = BTreeSet::new();
        for id in items {
            if let Some(item) = self.d.items.get(*id).cloned()
                && gone.insert(*id)
            {
                spans
                    .entry(item.lane)
                    .or_default()
                    .push((item.start, item.len.dur()));
            }
        }
        let groups: BTreeSet<u32> = gone
            .iter()
            .filter_map(|id| self.d.items.get(*id).and_then(|item| item.group))
            .collect();
        for id in &gone {
            self.take_out(*id)?;
        }
        // A group left with one clip is no group: the link icon goes.
        for group in groups {
            let left: Vec<ItemId> = self
                .d
                .items
                .iter()
                .filter(|(_, item)| item.group == Some(group))
                .map(|(id, _)| id)
                .collect();
            if let [only] = left.as_slice() {
                self.update(*only, |item| item.group = None)?;
            }
        }
        if ripple {
            for (lane, spans) in spans {
                let on: Vec<(ItemId, Tick, Tick)> = self.d.items.index().on_lane(lane).collect();
                for (id, start, _) in on {
                    let by = spans
                        .iter()
                        .filter(|(s, _)| *s < start)
                        .fold(TickDur::ZERO, |sum, (_, len)| sum + *len);
                    if by > TickDur::ZERO {
                        self.update(id, |item| item.start = floor_zero(start - by))?;
                    }
                }
            }
        }
        for sequence in sequences {
            self.sweep_transitions(sequence)?;
        }
        Ok(())
    }

    /// `mergeClips`.
    pub(crate) fn merge(&mut self, items: &[ItemId]) -> Result<(), CommandError> {
        let mut pieces: Vec<(ItemId, std::sync::Arc<Item>)> = Vec::new();
        for id in items {
            if pieces.iter().any(|(p, _)| p == id) {
                continue;
            }
            pieces.push((*id, self.item(*id)?));
        }
        if pieces.len() < 2 {
            return Ok(());
        }
        pieces.sort_by_key(|(_, item)| item.start);
        let (first_id, first) = pieces[0].clone();
        for pair in pieces.windows(2) {
            let (a, b) = (&pair[0].1, &pair[1].1);
            if a.lane != b.lane {
                return refuse("Only pieces on one lane can be merged.");
            }
            if a.content != b.content {
                return refuse("Only pieces of one clip can be merged.");
            }
            if a.start + a.len != b.start {
                return refuse("Merged pieces must touch.");
            }
            if a.offset + a.len != b.offset {
                return refuse("Pieces can be merged only in the order they were cut.");
            }
        }
        let (_, last) = pieces[pieces.len() - 1].clone();
        let Some(len) = ((last.start + last.len) - first.start).to_len() else {
            return Ok(());
        };
        let mut markers = Vec::new();
        for (id, piece) in &pieces[1..] {
            markers.extend(piece.markers.iter().cloned());
            let tied: Vec<ItemId> = self.d.items.index().tied_to(*id).collect();
            for sound in tied {
                self.update(sound, |s| {
                    if let Some(link) = &mut s.link {
                        link.to = first_id;
                    }
                })?;
            }
            self.d.items.remove(*id)?;
        }
        self.update(first_id, |item| {
            item.len = len;
            item.sound.fade_out = last.sound.fade_out;
            item.picture
                .motion
                .exit
                .clone_from(&last.picture.motion.exit);
            item.markers.extend(markers);
        })?;
        self.out.created = Some(first_id.any());
        Ok(())
    }

    /// `freezeFrame`.
    pub(crate) fn freeze(
        &mut self,
        id: ItemId,
        at: Tick,
        len: Option<TickLen>,
        still: Option<&Media>,
    ) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let Content::Media(cut) = &item.content else {
            return Ok(());
        };
        let kind = self.media(cut.media)?.kind.clone();
        if cut.take != Take::Whole || !matches!(kind, MediaKind::Video | MediaKind::Image) {
            return Ok(());
        }
        if at <= item.start || at >= item.start + item.len {
            return refuse("A freeze frame is made inside the clip.");
        }
        let media = match (&kind, still) {
            (MediaKind::Image, None) => cut.media,
            (_, Some(still)) => self.add_media(still)?,
            (_, None) => return refuse("A freeze frame of a video needs its still."),
        };
        let hold = len.unwrap_or(FREEZE_LEN).max(MIN_LEN);
        self.split_one(id, at, TickDur::ZERO)?;
        self.ripple(item.lane, at, hold.dur(), true, &[])?;
        let mut frozen = self.copy_of(&item)?;
        frozen.content = Content::Media(MediaCut::whole(media));
        frozen.start = at;
        frozen.offset = Tick::ZERO;
        frozen.len = hold;
        frozen.cut_in = None;
        frozen.link = None;
        frozen.markers.clear();
        frozen.sound = Sound::default();
        frozen.picture.motion = Default::default();
        frozen.name.clone_from(&self.media(media)?.name);
        drop_keys(&mut frozen);
        let made = self.insert_item(frozen)?;
        self.out.created = Some(made.any());
        self.out.selection = Some(vec![made]);
        Ok(())
    }

    /// `consolidateClips`.
    pub(crate) fn consolidate(
        &mut self,
        items: &[ItemId],
        file: &Media,
    ) -> Result<(), CommandError> {
        let mut pieces: Vec<(ItemId, std::sync::Arc<Item>)> = Vec::new();
        for id in items {
            if !pieces.iter().any(|(p, _)| p == id) {
                pieces.push((*id, self.item(*id)?));
            }
        }
        if pieces.len() < 2 {
            return refuse("Choose two or more clips to consolidate.");
        }
        if pieces.iter().any(|(_, p)| p.lane != pieces[0].1.lane) {
            return refuse("Only clips on one lane can be consolidated.");
        }
        pieces.sort_by_key(|(_, item)| item.start);
        let (keep, first) = pieces[0].clone();
        let end = pieces
            .iter()
            .map(|(_, p)| p.start + p.len)
            .max()
            .unwrap_or(first.start + first.len);
        let Some(len) = (end - first.start).to_len() else {
            return Ok(());
        };
        let media = self.add_media(file)?;
        for (id, _) in &pieces[1..] {
            self.take_out(*id)?;
        }
        let name = file.name.clone();
        self.update(keep, |item| {
            let mut fresh = Item::new(
                item.lane,
                item.start,
                len,
                Content::Media(MediaCut::whole(media)),
            );
            fresh.name = name;
            *item = fresh;
        })?;
        let sequences = self.sequences_of(&[keep]);
        for sequence in sequences {
            self.sweep_transitions(sequence)?;
        }
        Ok(())
    }

    /// `replaceClipMedia`.
    pub(crate) fn replace_media(
        &mut self,
        id: ItemId,
        file: &Media,
        enhanced: bool,
        copy_start: TickDur,
        source_start: Option<Tick>,
    ) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let Content::Media(cut) = &item.content else {
            return Ok(());
        };
        let media = self.add_media(file)?;
        let mut cut = cut.clone();
        let copy_start = copy_start.max(TickDur::ZERO);
        if enhanced {
            if media == cut.media {
                return Ok(());
            }
            cut.enhanced = Some(Enhanced {
                copy: media,
                copy_start,
                on: true,
            });
            if let Some(start) = source_start {
                let original = floor_zero(start) + copy_start;
                cut.time = with_in_point(&cut.time, item.offset, original).unwrap_or(cut.time);
            }
        } else {
            cut.media = media;
            cut.enhanced = None;
            cut.stream = None;
            if let Some(start) = source_start {
                cut.time =
                    with_in_point(&cut.time, item.offset, floor_zero(start)).unwrap_or(cut.time);
            }
        }
        self.update(id, |item| item.content = Content::Media(cut))
    }

    /// `setClipEnhanced`.
    pub(crate) fn set_enhanced(&mut self, id: ItemId, on: bool) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id) else {
            return Ok(());
        };
        let Content::Media(MediaCut {
            enhanced: Some(_), ..
        }) = &item.content
        else {
            return Ok(());
        };
        self.update(id, |item| {
            if let Content::Media(MediaCut {
                enhanced: Some(e), ..
            }) = &mut item.content
            {
                e.on = on;
            }
        })
    }

    /// `detachAudio`.
    pub(crate) fn detach(&mut self, id: ItemId) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let Content::Media(cut) = &item.content else {
            return Ok(());
        };
        let file = self.media(cut.media)?;
        let tied = self.d.items.index().tied_to(id).next().is_some();
        if file.kind != MediaKind::Video
            || !file.has_sound
            || cut.take != Take::Whole
            || item.sound.muted
            || tied
        {
            return Ok(());
        }
        let sequence = self.sequence_of(item.lane)?;
        let lane = lanes(self.d, sequence)
            .into_iter()
            .find(|lane| is_free(self.d, *lane, item.start, item.len, &[]));
        let lane = match lane {
            Some(lane) => lane,
            None => self.new_lane(sequence, Stack::Top)?,
        };
        let mut sound_cut = cut.clone();
        sound_cut.take = Take::Sound;
        sound_cut.enhanced = None;
        let mut sound = Item::new(lane, item.start, item.len, Content::Media(sound_cut));
        sound.offset = item.offset;
        sound.name.clone_from(&item.name);
        sound.sound = item.sound.clone();
        sound.filters = item.filters.clone();
        sound.link = Some(Link {
            to: id,
            kind: LinkKind::SoundOf,
        });
        self.update(id, |item| {
            item.sound.muted = true;
            item.filters.clear();
        })?;
        let made = self.insert_item(sound)?;
        self.out.created = Some(made.any());
        Ok(())
    }

    /// `reattachAudio`.
    pub(crate) fn reattach(&mut self, id: ItemId) -> Result<(), CommandError> {
        let Some(item) = self.d.items.get(id).cloned() else {
            return Ok(());
        };
        let video = match &item.link {
            Some(Link {
                to,
                kind: LinkKind::SoundOf,
            }) => *to,
            _ => id,
        };
        if !self.d.items.contains(video) {
            return Ok(());
        }
        let mut sounds: Vec<(Tick, ItemId)> = self
            .d
            .items
            .index()
            .tied_to(video)
            .filter_map(|s| {
                let sound = self.d.items.get(s)?;
                matches!(
                    &sound.link,
                    Some(Link {
                        kind: LinkKind::SoundOf,
                        ..
                    })
                )
                .then_some((sound.start, s))
            })
            .collect();
        if sounds.is_empty() {
            return Ok(());
        }
        sounds.sort();
        let filters = self.item(sounds[0].1)?.filters.clone();
        let sequences = self.sequences_of(&[video]);
        for (_, sound) in &sounds {
            self.d.items.remove(*sound)?;
        }
        self.update(video, |item| {
            item.sound.muted = false;
            item.filters = filters;
        })?;
        for sequence in sequences {
            self.sweep_transitions(sequence)?;
        }
        Ok(())
    }
}

/// Every key of an item taken off, each number left at its value.
fn drop_keys(item: &mut Item) {
    let p: &mut Picture = &mut item.picture;
    for a in [
        &mut p.offset_x,
        &mut p.offset_y,
        &mut p.scale,
        &mut p.rotation,
        &mut p.stretch_x,
        &mut p.stretch_y,
        &mut p.opacity,
    ] {
        a.keys.clear();
    }
    for effect in item.effects.iter_mut().filter_map(Entry::known_mut) {
        for param in effect.params.values_mut() {
            param.keys.clear();
        }
        effect.params.retain(|_, param| param.value.is_some());
    }
    for mask in item.masks.iter_mut().filter_map(Entry::known_mut) {
        for a in [
            &mut mask.x,
            &mut mask.y,
            &mut mask.scale,
            &mut mask.rotation,
            &mut mask.feather,
            &mut mask.expand,
            &mut mask.opacity,
        ] {
            a.keys.clear();
        }
    }
}

impl Ed<'_> {
    /// `compoundClips`: the clips become one item that plays them as they
    /// were, a sequence of their own placed where they started. Answers
    /// with the item.
    pub(crate) fn compound_clips(&mut self, items: &[ItemId]) -> Result<(), CommandError> {
        let sequence = self.showing()?;
        let mut picked: Vec<(ItemId, Item)> = Vec::new();
        for id in items {
            let Some(item) = self.d.items.get(*id).map(|item| Item::clone(item)) else {
                continue;
            };
            if picked.iter().any(|(held, _)| held == id) || self.sequence_of(item.lane)? != sequence
            {
                continue;
            }
            picked.push((*id, item));
        }
        let (Some(from), Some(to)) = (
            picked.iter().map(|(_, item)| item.start).min(),
            picked.iter().filter_map(|(_, item)| item.end()).max(),
        ) else {
            return refuse("Select clips to make a compound clip.");
        };
        let len = TickLen::new((to - from).get()).unwrap_or(TickLen::ONE);
        let highest = self
            .d
            .sequences
            .iter()
            .filter_map(|(_, s)| {
                s.name
                    .strip_prefix("Compound clip ")?
                    .trim()
                    .parse::<u64>()
                    .ok()
            })
            .max()
            .unwrap_or(0);
        let name = format!("Compound clip {}", highest.saturating_add(1));
        let frame = self
            .d
            .sequences
            .get(sequence)
            .map_or_else(Frame::hd, |s| s.frame.clone());
        let inner: crate::model::SequenceId = self.mint()?;
        let mut held = Sequence::new(name.clone(), frame);
        held.linkage = false;
        self.d.sequences.insert(inner, held)?;
        let mut homes: BTreeMap<LaneId, LaneId> = BTreeMap::new();
        for lane in lanes(self.d, sequence) {
            if picked.iter().any(|(_, item)| item.lane == lane) {
                let made = self.new_lane(inner, Stack::Top)?;
                homes.insert(lane, made);
            }
        }
        let ids: BTreeSet<ItemId> = picked.iter().map(|(id, _)| *id).collect();
        for (id, item) in &picked {
            let Some(lane) = homes.get(&item.lane).copied() else {
                continue;
            };
            let shift = item.start - from;
            let tied = item
                .link
                .as_ref()
                .is_some_and(|link| ids.contains(&link.to));
            self.update(*id, |held| {
                held.lane = lane;
                held.start = Tick::ZERO + shift;
                if !tied {
                    held.link = None;
                }
            })?;
        }
        // What was tied to a clip that went inside is no longer in reach.
        let all: Vec<ItemId> = self.d.items.ids().collect();
        for id in all {
            let outside =
                !ids.contains(&id)
                    && self.d.items.get(id).is_some_and(|item| {
                        item.link.as_ref().is_some_and(|l| ids.contains(&l.to))
                    });
            if outside {
                self.update(id, |item| item.link = None)?;
            }
        }
        let lane = self.first_free(sequence, from, len)?;
        let mut nest = Item::new(
            lane,
            from,
            len,
            Content::Nest(Nest {
                sequence: inner,
                time: TimeMap::default(),
            }),
        );
        nest.name = name;
        let id = self.insert_item(nest)?;
        self.out.created = Some(id.any());
        Ok(())
    }

    /// `breakCompound`: a compound clip's clips back on the timeline where
    /// the compound clip was, and the compound clip gone. With `keep`, what
    /// the compound clip had done to them goes with them: the part of the
    /// inside it showed, its opacity and volume, and its size and place.
    /// Without, the whole inside is put back as it was made.
    pub(crate) fn break_compound(&mut self, item: ItemId, keep: bool) -> Result<(), CommandError> {
        let Some(nest_item) = self.d.items.get(item).map(|held| Item::clone(held)) else {
            return Ok(());
        };
        let Content::Nest(nest) = &nest_item.content else {
            return Ok(());
        };
        let (from, to) = match &nest.time {
            TimeMap::Linear { src_in, speed } if keep => {
                if speed.display() != 1.0 {
                    return refuse("Set the compound clip back to its own speed first.");
                }
                let from = src_in.get() + nest_item.offset.get();
                (from, from + nest_item.len.dur().get())
            }
            _ if keep => {
                return refuse("Set the compound clip back to its own speed first.");
            }
            _ => (0, i64::MAX),
        };
        let p = &nest_item.picture;
        let (kept_scale, kept_x, kept_y) = (p.scale.value, p.offset_x.value, p.offset_y.value);
        if keep {
            let held = |a: &crate::model::Animated<f64>, v: f64| a.keys.is_empty() && a.value == v;
            if !(held(&p.rotation, 0.0)
                && held(&p.stretch_x, 1.0)
                && held(&p.stretch_y, 1.0)
                && p.scale.keys.is_empty()
                && p.offset_x.keys.is_empty()
                && p.offset_y.keys.is_empty())
            {
                return refuse(
                    "Take the compound clip's keyframes, turn and stretch off first, or use Break apart (clean).",
                );
            }
        }
        let outer = self.sequence_of(nest_item.lane)?;
        let inner = nest.sequence;
        let shift = if keep {
            TickDur::new(nest_item.start.get() - from)
        } else {
            nest_item.start - Tick::ZERO
        };
        // What the compound clip showed: the rest of the inside is cut off.
        if keep {
            for lane in lanes(self.d, inner) {
                let on: Vec<(ItemId, Item)> = self
                    .d
                    .items
                    .index()
                    .on_lane(lane)
                    .filter_map(|(id, _, _)| Some((id, Item::clone(self.d.items.get(id)?))))
                    .collect();
                for (id, held) in on {
                    let (s, e) = (held.start.get(), held.start.get() + held.len.dur().get());
                    if e <= from || s >= to {
                        self.take_out(id)?;
                        continue;
                    }
                    let (new_s, new_e) = (s.max(from), e.min(to));
                    if let Some(len) = TickLen::new(new_e - new_s) {
                        let head = new_s - s;
                        self.update(id, |cut| {
                            cut.start = Tick::new(new_s);
                            cut.len = len;
                            cut.offset = Tick::new(cut.offset.get() + head);
                        })?;
                    }
                }
            }
        }
        let (opacity, volume) = (p.opacity.value, nest_item.sound.volume.value);
        let times = |a: &mut crate::model::Animated<f64>, by: f64| {
            a.value *= by;
            for key in &mut a.keys {
                key.value *= by;
            }
        };
        let mut homes: Vec<LaneId> = Vec::new();
        for lane in lanes(self.d, inner) {
            let on: Vec<(ItemId, Item)> = self
                .d
                .items
                .index()
                .on_lane(lane)
                .filter_map(|(id, _, _)| Some((id, Item::clone(self.d.items.get(id)?))))
                .collect();
            let fits = |ed: &Self, candidate: LaneId| {
                !homes.contains(&candidate)
                    && candidate != nest_item.lane
                    && on.iter().all(|(_, held)| {
                        is_free(ed.d, candidate, held.start + shift, held.len, &[item])
                    })
            };
            let home = match lanes(self.d, outer)
                .into_iter()
                .find(|candidate| fits(self, *candidate))
            {
                Some(found) => found,
                None => self.new_lane(outer, Stack::Top)?,
            };
            homes.push(home);
            for (id, held) in on {
                self.update(id, |moved| {
                    moved.lane = home;
                    moved.start = held.start + shift;
                    if keep {
                        times(&mut moved.picture.opacity, opacity);
                        times(&mut moved.sound.volume, volume);
                        if kept_scale != 1.0 || kept_x != 0.0 || kept_y != 0.0 {
                            times(&mut moved.picture.scale, kept_scale);
                            times(&mut moved.picture.offset_x, kept_scale);
                            times(&mut moved.picture.offset_y, kept_scale);
                            moved.picture.offset_x.value += kept_x;
                            moved.picture.offset_y.value += kept_y;
                            for key in &mut moved.picture.offset_x.keys {
                                key.value += kept_x;
                            }
                            for key in &mut moved.picture.offset_y.keys {
                                key.value += kept_y;
                            }
                        }
                    }
                })?;
            }
        }
        self.d.items.remove(item)?;
        for lane in lanes(self.d, inner) {
            self.d.lanes.remove(lane)?;
        }
        self.d.sequences.remove(inner)?;
        self.d.view.tabs.retain(|tab| *tab != inner);
        if self.d.view.showing == Some(inner) {
            self.d.view.showing = Some(outer);
        }
        Ok(())
    }

    /// `closeGaps`.
    pub(crate) fn close_gaps(
        &mut self,
        on: &[LaneId],
        ranges: &[(Tick, Tick)],
    ) -> Result<(), CommandError> {
        let mut merged: Vec<(i64, i64)> = ranges
            .iter()
            .map(|(a, b)| (a.get(), b.get()))
            .filter(|(a, b)| a < b)
            .collect();
        merged.sort_unstable();
        let mut joined: Vec<(i64, i64)> = Vec::new();
        for (a, b) in merged {
            match joined.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => joined.push((a, b)),
            }
        }
        // From the right, so what moves never shifts a range still to do.
        for (from, to) in joined.into_iter().rev() {
            let mut busy: Vec<(i64, i64)> = Vec::new();
            for lane in on {
                for (_, start, end) in self.d.items.index().on_lane(*lane) {
                    let (s, e) = (start.get(), end.get());
                    if e > from && s < to {
                        busy.push((s.max(from), e.min(to)));
                    }
                }
            }
            busy.sort_unstable();
            let mut free: Vec<(i64, i64)> = Vec::new();
            let mut at = from;
            for (s, e) in busy {
                if s > at {
                    free.push((at, s));
                }
                at = at.max(e);
            }
            if at < to {
                free.push((at, to));
            }
            for (start, end) in free.into_iter().rev() {
                let by = TickDur::new(start - end);
                for lane in on {
                    let movers: Vec<(ItemId, Tick)> = self
                        .d
                        .items
                        .index()
                        .on_lane(*lane)
                        .filter(|(_, s, _)| s.get() >= end)
                        .map(|(id, s, _)| (id, s))
                        .collect();
                    for (id, s) in movers {
                        self.update(id, |item| item.start = s + by)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `makeCompoundUnique`: the compound clip gets a copy of what is
    /// inside it, so changing one no longer changes the other.
    pub(crate) fn make_compound_unique(&mut self, item: ItemId) -> Result<(), CommandError> {
        let Some(nest_item) = self.d.items.get(item).map(|held| Item::clone(held)) else {
            return Ok(());
        };
        let Content::Nest(nest) = &nest_item.content else {
            return Ok(());
        };
        let inner = nest.sequence;
        let Some(source) = self
            .d
            .sequences
            .get(inner)
            .map(|held| Sequence::clone(held))
        else {
            return Ok(());
        };
        let copy_id: crate::model::SequenceId = self.mint()?;
        let mut copy = source.clone();
        copy.name = format!("{} copy", source.name);
        copy.markers = Vec::new();
        self.d.sequences.insert(copy_id, copy)?;
        let mut made: BTreeMap<ItemId, ItemId> = BTreeMap::new();
        let mut regrouped: Vec<(u32, u32)> = Vec::new();
        for lane in lanes(self.d, inner) {
            let Some(held) = self
                .d
                .lanes
                .get(lane)
                .map(|held| crate::model::Lane::clone(held))
            else {
                continue;
            };
            let mut twin = held;
            twin.sequence = copy_id;
            let twin_id: LaneId = self.mint()?;
            self.d.lanes.insert(twin_id, twin)?;
            let on: Vec<(ItemId, Item)> = self
                .d
                .items
                .index()
                .on_lane(lane)
                .filter_map(|(id, _, _)| Some((id, Item::clone(self.d.items.get(id)?))))
                .collect();
            for (id, held) in on {
                let mut again = self.copy_of(&held)?;
                again.lane = twin_id;
                again.link = None;
                if let Some(group) = held.group {
                    let to = match regrouped.iter().find(|(from, _)| *from == group) {
                        Some((_, to)) => *to,
                        None => {
                            let to = self.tail_group(group, Tick::ZERO);
                            regrouped.push((group, to));
                            to
                        }
                    };
                    again.group = Some(to);
                }
                made.insert(id, self.insert_item(again)?);
            }
        }
        // The ties between clips inside carry over to the copies.
        for (old, new) in &made {
            let Some(link) = self.d.items.get(*old).and_then(|held| held.link.clone()) else {
                continue;
            };
            if let Some(to) = made.get(&link.to) {
                let link = crate::model::Link { to: *to, ..link };
                self.update(*new, |held| held.link = Some(link))?;
            }
        }
        self.update(item, |held| {
            if let Content::Nest(nest) = &mut held.content {
                nest.sequence = copy_id;
            }
        })?;
        Ok(())
    }
}

impl Ed<'_> {
    /// Whether `outer` holds `inner` as a compound clip, at any depth.
    fn holds(
        &self,
        outer: crate::model::SequenceId,
        inner: crate::model::SequenceId,
        depth: usize,
    ) -> bool {
        if depth > 16 {
            return true;
        }
        lanes(self.d, outer).into_iter().any(|lane| {
            self.d
                .items
                .index()
                .on_lane(lane)
                .filter_map(|(id, _, _)| self.d.items.get(id))
                .any(|item| match &item.content {
                    Content::Nest(nest) => {
                        nest.sequence == inner || self.holds(nest.sequence, inner, depth + 1)
                    }
                    _ => false,
                })
        })
    }

    /// `placeCompound`.
    pub(crate) fn place_compound(
        &mut self,
        sequence: crate::model::SequenceId,
        at: Tick,
    ) -> Result<(), CommandError> {
        let showing = self.showing()?;
        let Some(name) = self.d.sequences.get(sequence).map(|held| held.name.clone()) else {
            return Ok(());
        };
        if sequence == showing || self.holds(sequence, showing, 0) {
            return refuse("A compound clip cannot hold the timeline it is on.");
        }
        let len = TickLen::new(self.d.end_of(sequence).get()).unwrap_or(STILL_LEN);
        let lane = self.first_free(showing, at, len)?;
        let mut nest = Item::new(
            lane,
            at,
            len,
            Content::Nest(Nest {
                sequence,
                time: TimeMap::default(),
            }),
        );
        nest.name = name;
        let id = self.insert_item(nest)?;
        self.out.created = Some(id.any());
        Ok(())
    }
}
