# LynxCut roadmap

The one place that says what is open. Details and the reasons behind each
decision stay in `TIMELINE_RULES.md` (the section is named on each line).

**Keeping it honest.** Every patch updates this file in the same zip: a
finished item moves to its new state, a new idea gets a line the day it is
said, and nothing is dropped without a line saying why. States:

- **Open** - not started, or a bug not found yet.
- **Planned** - agreed, design written, not built.
- **Built** - written, not yet confirmed on a real build and run.
- **Verified** - built, run, and the owner confirmed it works.

Nothing below is marked Verified yet: the sandbox cannot compile, so only the
owner can move an item to Verified. Say "X works" and it moves.

## 1. Bugs

| Item | State | Notes |
|---|---|---|
| Effect one frame off while playing; Bulge first frame (B11, B12) | Open | Traces in patch 60; waiting for `LYNXCUT_TRACE=1` output of one play-through and one step-through across a cut. Also touches export. |
| Press inside an effect takes it (E3, patch 64) | Built | Effects with grips; masks not yet. |
| Playhead shows the frame before it (Owner's list 5) | Built | Touches preview, cut, scrub, export boundaries. May be tied to the bug above. |

## 2. Built, waiting for the owner to try (and report)

Patches 20-27: effect reset menu, scrub sound, Shift+J/L half speed, pinch
zoom, Option-drop insert, seam rows, GIF loop, Option-drag copy, Bulge handles
on layers, wider Bulge ranges, snap line, new row by drag, row height drag.
Later: Bulge hit box (patch 48), keys after app switch (K1), Stretch Line and
Zoom Blur/Lens Flare grips (E1, E2), effects inside a mask (M6), saving
(patch 44), scratch step 1 (patch 45), patch 59-61 fixes, inspector opens on
placing an effect, handles on tiny clips (patch 60).

Patches 89-115 (uncompiled until the owner reports a build): title bar and
Settings gear; text looks saved as presets; effect chains saved as presets
("My presets"); per-section eyes in Adjust; Shift+D effects bypass on the
monitor; link clips (patch 100, split keeps tails linked, patch 110); speed
menu on the badge and a Retime... row; paste attributes (Ctrl+Alt+V); reveal
in bin (Shift+F); caption word onset snapping; slip, slide and roll by key
(patch 104); sequence markers (Shift+M); select-by-track (click, Shift-click a
range, Cmd-click to add); auto-duck (Ctrl+Alt+D); frame-step sound; scratch
with a separate sound clip (patch 112); Option-click on the volume line adds a
key (patch 114); a linked group shows the clicked clip in the inspector (115); links survive every cut, duplicate and paste (117).

Patch 118: the app's name in one file (`brand.txt`, see `BRANDING.md`);
background looks and tint/depth sliders; accent in OKLCH sliders (Settings >
Appearance).

Patches 119-126 (uncompiled until the owner reports a build): retime moves
linked clips together and the waveform follows the speed (119-120); compound
clips - Make (Cmd+G), Break Apart, open inside, speed, titles and shapes
inside, keyframe retime, transform on the compound, breadcrumbs, bin shelf
"Compound clips" with rename/open/place/delete (121-125); scratch "use
everything I hear" (121); preview handles (126): corner/side scale about the
centre, Option+side squash one axis, Shift+side crop an edge, Shift+corner
crop two edges.

Patch 128 (uncompiled): compound clips - Make unique (copy of the inside),
Break apart now keeps the part the compound showed, its opacity, volume, size
and place, and Break apart (clean) puts the whole inside back; ripple delete
closes the gap on every unlocked lane (stretches still covered by another lane
stay open); trim mode on T (drag = slip, Option-drag = slide, drag a touching
cut = roll); drag an effect card's header to reorder.

## 3. Planned features, in the order to do them

0. **Library pane: one navigation column** (L8, L10, L11; patches 66-67) -
   Built: tap a page to fold its categories, dragged width remembered.
   Optional later: a "List spacing" setting.
0a. **Rows remember size, height and lock per project** (L9, patch 67) - Built.
   To do if wanted: row sizes as a default for new projects; zone layout (L1/L2).

1. **Captions** (high priority). Decisions CP1-CP6 are in TIMELINE_RULES (2026-12-07): auto from
   speech, characters per line + word highlight, one captions track at the top, captions follow
   their clip and re-time with speed, word boxes in the right panel, lower-third position that
   follows the aspect. Open points listed there. Built, uncompiled: lines of N characters (18) with a short hold
   (patch 86); real word timing from the speech engine and lines per caption (patch 87). Next:
   the word panel, follow/pin. Built, uncompiled (patch 88): words stored on each caption as clip
   markers, the spoken word drawn in yellow, Cmd+Shift+E over the In-Out range or whole timeline.
2. **Retime**: Cmd+R retime (patch 79, uncompiled, not yet tried): one selected clip goes
   into retime mode (amber border, "R 250%" badge); pulling an edge from its upper half
   changes the speed so the length follows the pointer, stopping at the neighbouring clip;
   the lower half still trims; Cmd+R again leaves the mode and the speed stays. Steady-speed
   clips only; Ramp Up/Down/Ease and audio pitch still to do. (The curve graph and presets
   are Built.)
2a. **Volume keyframes on the clip** (patches 82-83, uncompiled, not yet tried): Option-click a
   sound clip adds a dot on its volume line; drag a dot to move it in time and level; click a
   dot to change how the line arrives at it (straight, ease in-out, ease in, ease out; the
   dot turns amber when not straight); Option-click a dot removes it. Patch 83: the waveform is
   drawn shaped by the keys; Shift-click dots to pick several (ringed), then drag one to move
   them all together, in time and level. Next: pitch engine (semitones + cents, keep length),
   then pitch on the clip the same way.
3. **Effect presets**: save a clip's effects and grade as a named preset (N3).
4. **Sound board** (SB1-SB5; built in patch 68, uncompiled, not yet tried):
   the board folder is the truth and its sub-folders are the categories - a folder the user chooses, Show in Finder, export and import of
   all or part as a plain folder. A starter pack of CC0 sounds is a separate,
   later decision (`AUDIO_LIBRARY.md` is the old built-in-shelf plan).
5. **Numbers past the slider** for other effects (To do, 2026-12-04).
6. **Masks**: on effects-lane clips (needs the compositor to draw a treatment
   through a matte), keyframing a mask, and the mask's own hit box (H1).
7. **Scratch bake** (step 2) - after the current patches compile.
8. **Compound clips** (G1-G3) - Built (patches 121-125). Still to do: effects and
   masks on the compound itself (needs group compositing; for now refused);
   "Make unique" for a duplicated compound (copies share the inside by default);
   Break Apart that keeps the compound's timing, fades, opacity/volume and
   transform (effects become an adjustment layer); a clearer delete (clip only,
   spare compound stays on the shelf); keyframes set on the compound item itself
   are ignored; reversed compounds draw nothing; double-click to open; captions,
   auto-duck and render-selection do not see compound audio yet; orphan
   sequences left after a clip is deleted; a "linked x N" badge. Done in 128: Make
   unique; Break apart keeping settings (speed 100% only, no keys/turn/stretch on the
   compound; else use clean).
9. **Roll trim, slip and slide** (T2, T5) - Built by key (patch 104). Still to do:
   the T trim mode and dragging them with the pointer.
9a. **Planned next:** a property chip on a clip ("Volume v", Opacity, Scale, Position,
   Rotation) that picks which curve the clip's line shows, edited as the volume keys are;
   "use everything I hear" for the scratch (renders the mix under the clip to a temporary
   sound); DTW word timing for Whisper (check the whisper-rs 0.16 API first); rename a
   marker; a linked-selection toolbar button (the key is Ctrl+Shift+L).
9b. **Preview handles, next:** skew (Shift+Option+side slides that edge along
   itself; Shift+Option+corner leans both ways; Skew X/Y fields in the inspector;
   Built, patch 127; held numbers, not keyframable; the on-screen outline and
   handles stay square until a lean-aware outline is drawn; titles, shapes and
   compounds ignore it); then a
   Corner pin feature (four free corners; Shift+Option+corner moves one corner;
   perspective as a mirrored pair). Guide-snapping on corner drag was lost when
   Shift became crop - put it back on another key if missed.
9c. **Editor behaviour review:** ripple delete, sync lock, snapping, trim modes
   (T trim mode and ripple delete: Built, patch 128; sync lock as a setting, snapping and the
   other trim modes still to review), one list that mixes Adjust, effects and masks in
   a single order (needs the compositor's fixed order opened up; for now the
   Effects cards reorder by drag), ducking settings UI,
   Premiere/Vegas key sets do not bind the new actions yet, key-set name does not
   follow brand.txt, reveal-in-bin scroll, word panel and caption position.
9d. **Presets:** rename/delete/import/export; transition, motion, colour-grade
   and bundle presets. Import: ASS subtitles, Lottie; check .cube LUTs.
9e. **Retime:** Ramp Up/Down/Ease and audio pitch; pitch engine; DTW word timing
   for Whisper (and medium / large-turbo models).
9f. **Translations:** the new keys (compound, scratch.everything, scratch.mixFailed,
   and earlier ones) are English in all 26 locales.
10. **Layout**: row heights saved with the project, zones, named layouts
    (L1-L7); Option-copy onto a new row (L6).
11. **Native Mac menu bar** (H2; built in patch 73, uncompiled, not yet tried on a Mac).
12. **Empty-timeline start screen.**
13. **Small:** effect thumbnails animate on hover; snap line for transitions
    and captions; phone layout for the patch 24-27 timeline changes.

## 4. Cleanup and identity

- Remove or repoint the update checker in Settings (still points at Concat).
- Keep the Concat credit and AGPL-3.0-or-later notices.

## 5. Owner to-dos

GitHub name; footage type and length for the demo; icon ear shape; real app
name and icon files; macOS signing and notarising; Windows signing.

## 6. Questions waiting for an answer

- Did "horizontal row" also mean the inspector tabs, or only the library
  chips (M1)?

## 7. Decided against

- Fold the library column to icons, and pinned page names (patch 67): the
  column stays one width, and a tap on the current page folds its categories.
- Option-drag on a preview Bulge handle to add a second bulge: a second bulge
  is its own clip, made by duplicating the first (patch 61).

## Save and close checks (user to run; 2026-12-04)
1. Edit, Cmd+S: "Project saved" shows; quit; reopen: the edit is there.
2. Edit, do not save, Cmd+Q: the dialog asks. Yes: reopen shows the edit. No: reopen offers the recovery copy.
3. Edit, do not save, File > Close project (or Cmd+W): the in-app sheet asks, with Cancel.
4. Make a project folder read-only, edit, Cmd+S: an error notice shows and the project stays marked unsaved.
