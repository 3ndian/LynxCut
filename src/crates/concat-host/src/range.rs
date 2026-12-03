// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! A stretch of the timeline exported on its own: the edit with only that
//! stretch kept, moved to start at zero.
//!
//! It is made with the edits a person would make by hand - delete what is
//! outside, trim the clips the marks cut through, slide what is left back -
//! so every key, fade, speed curve and transition inside the stretch is
//! carried the way the editor carries it, and the exporter learns nothing
//! new. The copy is never saved and the project is not touched.

use concat_doc::commands::{self, ClipMove, Command, Edge};
use concat_doc::model::{ItemId, Model};
use concat_doc::{Document, Tick};

/// The edit as it would be with only `from` to `to` kept and that part
/// moved to the start. An error says in words why the marks cannot be
/// exported.
pub fn trimmed_to(
    project: &Document<Model>,
    from: Tick,
    to: Tick,
) -> Result<Document<Model>, String> {
    if to <= from {
        return Err("The In mark has to come before the Out mark.".to_owned());
    }
    let sequence = project
        .view
        .showing
        .ok_or_else(|| "There is no timeline open.".to_owned())?;
    let lanes: Vec<_> = project
        .lanes
        .index()
        .of(sequence)
        .map(|(id, _)| id)
        .collect();

    let mut outside: Vec<ItemId> = Vec::new();
    let mut trims: Vec<Command> = Vec::new();
    let mut moves: Vec<ClipMove> = Vec::new();
    for lane in lanes {
        for (id, _, _) in project.items.index().on_lane(lane) {
            let Some(item) = project.items.get(id) else {
                continue;
            };
            let start = item.start;
            let end = item.start + item.len;
            if end <= from || start >= to {
                outside.push(id);
                continue;
            }
            if start < from {
                trims.push(Command::TrimClip {
                    item: id,
                    edge: Edge::Head,
                    delta: from - start,
                    ripple: false,
                });
            }
            if end > to {
                trims.push(Command::TrimClip {
                    item: id,
                    edge: Edge::Tail,
                    delta: to - end,
                    ripple: false,
                });
            }
            let kept_from = if start > from { start } else { from };
            moves.push(ClipMove {
                item: id,
                start: Tick::ZERO + (kept_from - from),
                lane: None,
            });
        }
    }
    if moves.is_empty() {
        return Err("There is nothing between the marks.".to_owned());
    }

    let mut document = project.clone();
    let mut make = |command: Command| -> Result<(), String> {
        let (after, _) = commands::made(&document, &command)
            .map_err(|error| format!("The part between the marks could not be cut out: {error}"))?;
        document = after;
        Ok(())
    };
    if !outside.is_empty() {
        make(Command::RemoveClips {
            items: outside,
            ripple: false,
        })?;
    }
    if !trims.is_empty() {
        make(Command::Batch { commands: trims })?;
    }
    // Last: the trims leave each clip at its place on the original
    // timeline, and this slides them all back by the same amount.
    if from > Tick::ZERO {
        make(Command::MoveClips { moves })?;
    }
    Ok(document)
}
