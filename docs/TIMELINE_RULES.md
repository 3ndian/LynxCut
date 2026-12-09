# Timeline and editing rules

> **Where things stand lives in `ROADMAP.md`.** This file is the record of
> rules and decisions, and of each patch; the lists called "To do" below are
> older and the roadmap supersedes them.

The single source of truth for how the editor behaves. When a behaviour
changes, edit its rule here in place (do not add a "later we changed it"
note): the file always describes how things work now, and the history is
in git. A rule marked **Proposed** is agreed in principle but not built.
Each rule has a stable ID so other documents and tests can point at it.

Status key: **Built** (in the app), **Proposed** (not built yet).

## Playhead

- **P0 (Built, unverified).** The playhead shows the frame before it, as in
  Resolve. A playhead on a frame boundary shows the frame that ends there; one
  inside a frame shows that frame; at the very start, the first frame. So a
  cut at the playhead (Cmd+B) leaves the frame in view on the near side of
  the cut. The monitor, which clips' handles show, and Save frame use this
  frame; cuts, splits, trims, timecode, and every animated value and key
  (handles included) still use the playhead itself, because a handle must
  read the same instant its key is written at. Decided 2026-12-03: they stay at the playhead; only the picture and
  which clips show use the frame in view. An animated effect's picture can
  therefore be one frame behind its handle. On
  the ruler a short bar on its bottom edge, one frame wide at the zoom (at
  least 3 px), sits on the near side of the playhead and marks the frame
  being viewed.

- **P1 (Built).** The playhead moves only by: clicking or dragging on the
  ruler, the transport and keyboard controls (including the playhead jump
  keys, J/K/L and the arrow keys), and the Scrub station. Clicking a clip
  or an empty part of a lane does **not** move it.
- **P2 (Built).** There is no cut button riding on the playhead; cutting
  is the keyboard shortcut, the tray button and the menus.

## Selecting

- **S1 (Built).** Clicking a clip selects it (Shift adds or removes).
  Clicking an empty part of a lane clears the selection.
- **S2 (Built).** Dragging a rectangle over the lanes selects each clip it
  touches while the mouse is still down; Shift keeps the old selection.

## Cutting

- **C1 (Built).** The cut shortcut (default Cmd+B in the Razor Classic
  key set, Cmd+K or S in others) cuts the selected clips that the
  playhead crosses. If none of the selected clips is under the playhead,
  or nothing is selected, it cuts every unlocked clip under the playhead.
- **C2 (Built).** Right-click Split cuts only the clip clicked, and does
  nothing when the playhead is not on it.

## Placing and moving clips

- **M1 (Built).** Placing or moving a clip onto a row **overwrites** what
  is under it on that row: clips fully covered are removed, clips partly
  covered are cut back to the new clip's edge, a clip that holds the whole
  span is cut in two around it. One undo step. Locked rows are skipped.
- **M2 (Proposed).** Holding Option while dropping from the bin inserts
  instead (later clips on the row are pushed along).
- **M3 (Built).** Dropping on the line between two rows, above the top
  row, or below the bottom row creates a new row there and puts the clip
  (or clips) on it at the drop position. The line's target is at most 6
  px each side and never more than a quarter of the shorter row beside it.
- **M4 (Built).** The clip's left edge goes where the pointer is, snapped
  to nearby edges and the playhead when snapping is on. Several cards
  dragged together are laid end to end from there; the drag shows every
  clip.
- **M5 (Built).** Files dragged in from Finder are imported to the bin and
  laid on the timeline. If the lanes saw where the drag was, they land
  there (rules M1, M3, M4); otherwise at the playhead on the lowest free
  row. While the drag is over the lanes a placeholder clip follows the
  pointer.
- **M6 (Proposed).** Dropping a title or effect on a line between rows
  makes a new row like M3.

## Duplicating

- **D1 (Built, unverified).** Holding Option when a drag starts on a clip
  drags a copy: the clip grabbed stays put, the copy follows the pointer
  (shown in the echo) and is laid where it is let go, by the same overwrite
  rule as a move. One undo removes the copy. Option read from the window's
  key presses, so it should be down before the press. Every selected clip
  is copied.

## Trimming

- **T1 (Built).** Dragging a clip's edge trims that clip only (ripple
  follows the Magnetic setting).
- **T2 (Proposed).** Holding a key while dragging changes the edit, as in
  Resolve: Option = ripple, Shift on a seam between touching clips = roll
  (both clips change, their total stays), Y or U tool toggles for slip
  and slide (as in Premiere). Needs new document commands for roll, slip
  and slide.

- **T3 (Proposed).** A modified drag never gets stuck at a footage limit.
  Slip stops at the first or last frame of the source and shows a short
  "no more footage" cue on the clip; the drag stays live and moves again as
  soon as the pointer comes back. Slide: if a neighbour runs out of footage
  to grow into, the dragged clip carries on as a plain move (rule M1,
  overwriting) instead of stopping. Roll stops at whichever side has less
  footage left, with the same cue. Nothing is changed until the mouse is
  released, and one undo reverts the whole drag.

- **T5 (Agreed, not built).** At a cut between two touching clips the
  pointer's side picks the edit, as in Resolve: hovering just left of the
  cut trims clip A's tail only; hovering just right of it trims clip B's
  head only. A roll (the cut moves, A and B change together, total length
  stays) happens when the pointer sits on the cut itself, or while a
  modifier key is held, and only when footage exists on both sides; with no
  spare footage the drag falls back to a plain trim (T3 cue). Needs the
  roll command of T2.

- **T4 (Built, unverified).** An animated GIF loops. Dropped on the
  timeline it appears once at its own length. Dragging either edge past
  that length is always allowed and just keeps repeating the GIF (the right
  edge continues the loop; the left edge extends it backwards, starting
  mid-loop so the picture stays in step). Every other file still stops at
  its first and last frame. v1 has no on/off switch: every GIF loops. A
  per-clip Loop toggle is a later option.

## Compound clips (agreed, not built)

- **G1.** Right-click, then Compound clip wraps the selected clips in a
  sub-sequence and leaves one ordinary clip behind. It can be stretched,
  sped up, faded and given effects like any clip. No limit on how many, or
  on compounds inside compounds.
- **G2.** Double-clicking a compound clip opens its inside as the timeline.
  A breadcrumb bar above the timeline shows the path (Main > Intro > Logo);
  clicking any crumb jumps straight there. Esc or the back arrow goes up one
  level. Easy navigation is a design goal, since Resolve's is hard.
- **G3.** Needs: a command that wraps clips into a sequence, export and
  playback reading nests (the model has the clip type, nothing renders it),
  and the breadcrumb UI.

## Click Add in the media bin

- **A1 (Built).** The + button on a bin card places the clip at the
  playhead on the first row with room and never overwrites; a new row if
  none has room. Decided: keep as is.

- **M5/M6 update (Built, unverified).** Holding Option while dropping files
  from the bin onto a row inserts: a clip under the drop point is cut in two
  there, everything on that row from there on moves later by the files'
  length, and the files go in the gap. Without Option a drop overwrites as
  before. The Option state is read from the window's key presses, so
  Option should be down before the drop (before the drag is safest).
  A title, shape, filter, effect or adjustment layer dropped on a seam
  between rows, or past the top or bottom row, gets a row of its own there,
  as files do (one undo). Transitions and sound layers do not use seams.

## Rows and layout

- **L6 (Built, unverified).** Dragging a clip until it is halfway into the
  space above the top row or below the bottom row lights that edge of the
  lanes (accent glow); letting go there makes a row for it (one undo). The
  clips already there are not touched. With Option held (copy) the copy
  goes to an existing row, no new row yet.
- **L7 (Built, unverified).** The lower edge of every row's header is drawn
  two pixels thick and lights up under the pointer. Dragging it sets that
  row's height freely (28 to 320 px); double-click hands the row back to
  its Small/Medium/Large/Auto setting, and picking a size from the row's
  menu also replaces a dragged height. Heights are kept (patch 67, L9). The three-zone layout of L1 (a divider that moves the whole
  effects band or audio zone) is still to do: for now each row is sized on
  its own, so making all audio rows small gives the same result by hand.

- **L1 (Proposed).** Three zones: a thin effects/titles band on top (one
  row by default), the video rows (three shown by default; empty ones are
  placeholders that become real rows when something is placed), and one
  small audio row at the bottom.
- **L2 (Proposed).** Draggable dividers between zones; their positions are
  saved with the project and remembered as the default for new timelines;
  named layout presets.
- **L2b (Agreed, not built).** The lines under the rows on the left side of
  the timeline are drawn a little thicker so they look grabbable. Dragging
  the line between video and audio moves that divider up or down; dragging
  the line between the video rows and the effects/adjustment band sets how
  many of its rows show.
- **L3 (Proposed).** The video zone always has a fixed-height spare strip
  above its top row (a new-layer drop target). The video zone scrolls on
  its own and auto-scrolls when a drag nears its edge; the other zones
  and the dividers do not move on scroll.
- **L4 (Proposed).** Settings choice: put a video's sound on the audio row
  as a linked pair, or keep it inside the clip. Right-click Split sound /
  Join sound per clip. Default: inside the clip.
- **L5 (Built).** A video or image row is 80 px high by default (the
  filmstrip frames are 64 px tall). Each row can be set Small, Medium or
  Large from its own menu.

- **L6 (Open question).** Which rows titles and effects may sit on. Today
  every row is the same kind of lane, so they can go on any row, above or
  below video. Options: keep that, or fix a layout like Resolve (video,
  titles and effects anywhere; audio always at the bottom) versus CapCut
  (effects and titles above video). Related to L4 (where a video's sound
  lives). Decide together with L1-L4.

## Bulge effect

- **B8 (Built, unverified).** Wider ranges that the handles follow.
  Strength -300 to 500 (a swell of 100 is five times the size at the centre
  and keeps growing without turning inside out; a sink is gentler).
  Softness stays 0 to 100 so the grip covers all of it, but 100 is now far
  softer than before: the fade reaches three times past the rim.
- **B9 (Built, unverified).** An effect laid as a layer (everything from
  the Effects shelf) shows its grips when that layer's clip is selected on
  the timeline, over the whole frame. This was why Bulge showed no handles:
  they were only drawn for a selected picture's own effect chain.
- **B11 (Built, unverified).** Strength gets an on-picture pull
  arrow inside the oval, from the centre dot: drag up to strengthen, down to
  weaken, past the centre to sink (the arrow then points down). Its length
  follows the value and a small label shows it. Full set of grips: Turn
  (round, above the top), Strength (arrow), Move (centre dot), Width and
  Height (squares on the right and bottom edges), Corner (both sizes), and
  Softness (hollow dot on the left with the dashed ring where full strength
  ends). Strength range stays -300 to 500, so the arrow is drawn with a soft
  limit and the number is the truth.
- **B10 (Rule).** A grip must always cover the whole range of the slider it
  stands for. Widen one and the other in the same change. Strength has no
  grip yet; polish idea: a ring that grows with it.

- **B1 (Built, unverified).** A new effect, "Bulge" (Fisheye stays as it
  is). A bulge is an oval on the clip's picture, not the whole frame. The
  preview draws its box and, inside it, a ring where full strength ends.
  Handles, as for masks: the centre dot moves it, the one on the right edge
  sets the width, the one on the bottom edge the height, the corner both
  together (keeping the proportion), the round one above turns it
  (Shift snaps to 15 degrees), and the hollow one inside the left edge sets
  Softness (at the left edge none, at the middle all).
- **B2 (Built, unverified).** Sliders in the effects panel: Strength
  (negative values pinch inward: the sunken version), Width, Height,
  Rotation, Softness (how gradually the bulge blends into the untouched
  picture; 0 is a hard edge) and Position X/Y. A bulge near the frame edge
  fades out; the picture never tears.
- **B3 (Built, unverified).** Several Bulge effects can sit on one clip
  (for example two eyes). Only one at a time shows its box and handles; each
  of the others is a hollow dot at its centre. A newly added bulge is the
  current one. Pressing another bulge's dot makes it current and starts
  moving it. The handles show while the clip is the only one selected, so
  clicking empty picture (which deselects it) hides them. Esc puts the
  handles away for the selected clip and leaves a dot for every bulge; a
  press on a dot, a click on the bulge's row in the effects panel, or adding
  another effect brings them back. Clicking a row in the panel also makes
  that bulge the current one. Dragging a handle writes a key at the
  playhead for a number that has keys, otherwise its value; one undo step
  per drag. Handles are drawn in the app's accent colour.
- **B4 (Proposed).** Position, Size, Strength and Softness can all carry
  keyframes, so a bulge can follow a face, grow or soften over time.

- **B5 (Proposed).** Softness also has a handle on the preview: a dashed
  outer ring around the bulge, dragged outward to soften. Softness 0 gives
  a hard edge. A bulge near the frame edge fades to nothing there; the
  picture never tears.
- **B6 (Proposed).** A separate effect, "Stretch line" (pixel stretch). A
  horizontal or vertical line, across the whole frame by default (position
  handle on the preview; the owner chooses position and axis). Everything on
  one side of the line is pushed away from it by the Stretch length, and the
  gap that opens is filled with copies of the line's pixels (so the rest of
  the picture, such as a chin, keeps its shape and just moves). Controls:
  Axis, Line position, Stretch length, Direction (which side moves), Mode
  (push, default; or cover), optional Band width and Softness. All can carry
  keyframes. Read from the owner's reference screenshots; to be checked
  against a moving example before it is final. Handles (Built,
  unverified), shown and put away the same way as a Bulge's: the middle
  moves the line and where along it the stretch is, the right one sets the
  band's width, the lower one the stretch's length.

- **B7 (Built, unverified).** "Twirl" (not the Swirl transition): an oval of
  the picture twisted round its middle, with the same shape, softness and
  position controls and the same handles, dots, Esc and panel pick as a
  Bulge. Twist is in degrees (negative turns the other way, several full
  turns allowed), strongest at the middle and fading to the rim as Softness
  rises.

## All effects

- **X1 (Built, unverified).** Every effect in the Filters, Effects and
  audio effect lists has one reset button (a circular arrow) in its header,
  beside the order arrows and the trash. It opens a small menu: Reset values
  here (every value back to its default at the playhead; a keyframed knob
  gets a default-valued key there, other keys stay), Reset everything
  (values and all keyframes), Remove keyframes (keeps the current look as a
  fixed value). One undo step each. No per-knob buttons and no change dots:
  double-clicking a knob's name already resets that one control. Not on the
  colour (Adjust) panel yet.

## New effects agreed (not built)

- **N1 (Proposed).** Video: Bulge (B1-B5), Stretch line (B6).
- **N2 (Built).** Audio: Bitcrusher, Overdrive (Drive control), Ring
  modulator (Frequency control). Package chains may only use filters on the
  allowlist in `concat-effects/src/filters.rs` (no `aeval`), and aliases are
  lowercase letters, digits and dashes. Ring modulator uses `tremolo` at full
  depth, so the original voice stays under the metallic tone; a true ring
  modulator needs a filter that is not on the list.
- **N3 (Proposed).** Save a clip's effects and colour grade together as a
  named preset, reusable on any clip.

## Keyboard focus

- **F1 (Built, unverified).** Clicking a button or menu with the mouse never
  makes Space (or the arrows, on tab strips and segmented controls) act on
  that control afterwards. Space always plays/pauses unless the control was
  reached with Tab. Implemented as: the control only answers Space when its
  keyboard ring is showing (focus came from Tab). Number fields and text
  boxes still take their own keys while being typed in. Arrow keys on
  steppers, knobs and sliders still adjust them after a click (deliberate);
  say if that should change too.

## Preview view

- **V1 (Built, unverified for pinch).** On the preview window: pinch (trackpad
  or two fingers) zooms smoothly about the fingers' middle; Ctrl/Cmd + wheel
  zooms about the pointer; plain wheel pans; drag pans; a double click or the
  Fit button (to the right of the quality picker, enabled once the view has
  moved off fit) puts it back to fitting the pane. Zoom range 2% to 800%.

## Sound while scrubbing

- **SA1 (Built, unverified).** Settings > Sound while scrubbing (off by
  default, so the feel can be tested): dragging the playhead on the timeline
  while stopped plays the sound at the speed of the drag, forward or
  backward, with the pitch kept the same at every speed (a time-stretch, like
  Audio Stretch Lite, not a record). It is silent when the
  mouse holds still (no looping of one frame) and dies about 80 ms after the
  last move. Nothing while playing. If it lags or clicks on a machine, turn
  it off. The scratch recorder (SC1) will always have sound, and when a hold
  is asked for it repeats the stretch under the head at rate 0 (engine:
  `Playback::scrub(position, rate, hold)`).

## Scratch recording (agreed, not built)

- **SC1.** Record, then drag a jog pad (mouse or trackpad) over the selected
  clip like a DJ deck: sideways movement moves the clip's position, right
  forward and left backward, faster drag faster playback. The sound follows.
- **SC2.** On Stop, the move becomes a NEW clip whose length is the length of
  the scratch, with the recorded path as its speed curve. It lands where the
  playhead was when recording started, on the first row with room, never
  overwriting (as the + button does). The original clip is untouched.
- **SC3.** No J/K/L or arrow-key scratching for now. Applying a recording to
  the selected clip instead is a possible later extra.
- **SC4 (sound while recording).** Recording stays on until Stop is tapped.
  Finger down and moving: sound at the drag's speed, pitch unchanged.
  Finger down and still: the frame's sound repeats over and over (held
  frame, as in a YTP). Finger lifted: silent, but recording goes on and the
  finger may go down again as often as wanted.
- **SC5 (what is kept).** What was heard is what is kept: the recorder
  captures the sound it played into an audio clip placed under the new video
  clip, and the video follows the recorded position over time. Lifted-finger
  stretches are held frames with silence. This avoids relying on a speed
  curve for a held frame, whose sound cannot repeat the way the recorder's
  does (speed curves clamp very slow speeds).
- **SC7 (play button).** The recorder station has a Play button beside
  Stop: it plays the clip forward at normal speed and records that path, so
  one may play parts and drag parts in one take. Dragging still works
  whenever Play is off.
- **SC6.** Needs the scrub sound of SA1 first, the engine's `hold` mode for
  finger-down-and-still, and `Playback::scrub_end` for finger-up.

## Timeline ruler

- **R1 (Built).** Grid lines and ruler labels share one spacing, chosen as
  the smallest of 1/30, 0.1, 0.5, 1, 5, 15, 30, 60, 120, 300 ... seconds
  that leaves at least about 90 px between lines. Each spacing nests in
  the next (15, 30 and 60 line up).

## In and Out, and export

- **E1 (Built).** I and O set the In and Out marks at the playhead (an
  Out at or before the In removes the In, and the reverse); Alt+X clears
  both. The range is tinted on the lanes and, stronger, on the ruler. Marks
  are not saved with the project.
- **E2 (Built).** The Export sheet has an "Only part of the timeline"
  switch with Start and End times. They open on the In and Out marks
  (switch on) or the whole timeline (switch off); either can be typed
  (`1:15`, `1:15.5`, `75`). The sheet's duration and size estimate follow
  the chosen part. The exported file is exactly that part, as it plays
  there.

## Playback

- **K2 (Built, unverified).** Shift+L plays forward and Shift+J backward at
  half speed (0.5x, readout shows it), from rest or from any speed. A plain
  J or L after it goes to 1x. Rebindable like the other shuttle keys.

- **K1 (Built).** J plays backward, K stops, L plays forward; repeated
  presses step 1, 2, 4, 8 times speed. Pitch is kept unless the Settings
  switch says to follow speed. No speed readout is shown.

## Owner's list, 2026-12-03 evening (to work through one at a time)

1. **Bulge handles missing (fixed, unverified; see B9).** Select the clip on the
   timeline and the Bulge handles must show. Cause not found by reading;
   next step is a log line saying why the overlay skips them.
2. **Handles follow the sliders (rule).** Whenever an effect's slider can
   go further than its on-screen handle (Bulge strength and softness now
   do), the handle must be updated to match: no handle may stop short of
   what the slider allows, and moving the slider moves the handle.
3. **Bulge effect polishing (to do).** Handles for the wider ranges, feel
   of the new curves, grips for strength, a check of the shader on a real
   machine.
4. **Snap lines while moving clips (built, unverified).** While a clip is dragged and
   it lines up with another clip's edge (or the playhead), a line shows at
   that edge, so alignment is visible. Snapping itself exists; the line is
   what is missing (the overlay has guides for the stage, not the lanes).
5. **Playhead shows the frame before it (to do, needs a decision).** As in
   Resolve, the frame under the playhead is the one that ends at it, so a
   cut at the playhead (Cmd+B) leaves no frame on the wrong side. Touches
   preview, cut, scrub and export boundaries; to be read carefully first.
6. **New row by dragging past the top or bottom row (built, unverified).** Dragging a clip (an
   effect on the top row, say) above the top row lights a line on the top
   edge of the timeline window; letting go there makes a new row and puts
   the clip on it. Same at the bottom edge. Today a row can only be made
   with the add-track control or on a seam (M5/M6).
7. **Resizable rows (built, unverified; zones still to do).** The effects/titles zone and the audio zone
   can be made taller or shorter by dragging the lines between zones, so
   one can show mostly video. Thicker lines on the left so they look
   grabbable.
8. **Effect thumbnails animate on hover (to do).**
9. **Roll trim shortcut: T** (trim mode, as in Resolve), then drag the cut.
   Also hover-side trims (T5).
10. **Option-drag duplicate (built, unverified).** Test added for the
    risky part (the preview's ids match the real ones).

## To do (kept 2026-12-03)

Built but never compiled or run (patches 20-27): effect reset menu, scrub
sound, Shift+J/L half speed, pinch zoom, Option-drop insert, seam rows, GIF
loop, Option-drag copy, Bulge handles on layers, wider Bulge ranges, snap
line, playhead-shows-the-frame-before, new row by drag, row height drag.

Left out on purpose or not reached:
- Row heights are not saved with the project (L7). The layout zones
  (effects/titles band, video, audio) with dividers that move whole groups,
  remembered per project and as a default, and named layout presets (L1,
  L2, L2b, L3) are still to do.
- A copy made with Option never makes a new row (L6); it lands on an
  existing row.
- Mask grips and every animated value read the playhead, not the frame in
  view (P0, decided to keep); the timecode and frame step do too.
- Roll trim, hover-side trim at a cut, the T key (T5), and the slip and
  slide commands (T2) are not built.
- Bulge: shader never compiled by us; the strength arrow is untried; Twirl and
  Stretch Line did not get wider ranges.
- Snap line shows for clip drags and trims on the lanes only, not for
  transitions or captions.
- Effect card thumbnails do not animate on hover.
- Phone layout: none of the patch 24-27 timeline changes are wired there.
- Effect presets (where they live), scratch recorder with its Play button
  (SC1-SC7), compound clips (G1-G3), captions (high priority), Cmd+R retime,
  sound library, empty-timeline start screen, Mac menu bar.
- Owner to-dos: GitHub name; footage type and length; icon ear shape.
- Settings still has the original app's update checker, pointed at the
  original project's releases; to remove or repoint (touches the Settings
  pane, its Slint page and the locale files).

## Patch 34 notes

- **D1 (fix).** Option is now read from the press on the clip itself (the lanes
  add 100 to the edge number), not only from key events, which did not
  always report a lone Option on a Mac. Option-drag makes a copy and lays it
  where you let go.
- **C1 (Built, unverified).** Paste at the playhead (nothing selected to
  follow): where the copies' own row is free at that spot they stay on it;
  otherwise they go up to the nearest row above that is free and unlocked
  for the whole group. If no row above is free, the old nearest-fit on the
  row stays. (A new row at the top is not made yet.)
- **Saving (as built).** The project file is written about 1.5 s after the
  last change, and by Cmd+S. Owner's wish: Cmd+S as the real save plus an
  autosave every 5-10 minutes to a recovery copy. Not built; awaiting the
  owner's choice.

## Patch 35 notes

- **B14 (Built, unverified).** Found from the owner's screenshots: Slint draws a
  Path's viewbox at one scale on both axes, so the 1000 x 1000 units the
  handle outlines were written in drew a 30 x 55 percent box at 17 x 55 percent of
  the frame wide, and any turn came out a rhombus, with the grips (placed by
  fractions) off its corners. The outlines of the Bulge, Stretch Line and
  masks are now written in thousandths of the frame's width down as well as
  across, and the overlay's viewbox is as tall as the frame is. The brush
  stroke in flight (vision.rs) still has the old units and may be off the
  same way; check it.
- **B15 (Built, unverified).** Pressing a Bulge handle opens the inspector's
  Effects tab, so the sliders are there while it is handled.
- **Owner's queue (not built):**
  - Detached audio goes to its own area under the video clips; a setting to
    choose between fixed title/effects areas and clips anywhere (audio
    still apart).
  - The library's tab row (media, audio, text, effects) should not need a
    scroll to reach; maybe pinned below the media bin.
  - Seam drag (T5): touching clips, drag from the seam rolls; if the clip
    after has no more footage the clip after moves left to stay stuck;
    left of the seam trims only clip A; three cursors.
  - Save: Cmd+S is the real save; a recovery copy every 5 minutes (setting
    1-10) beside the project; offer to restore after a crash; Save / Don't
    Save / Cancel on close; a setting for save-after-every-change.
    Touches close, tab close, open, restart; do as its own patch.

## Speed ramps (owner wants this easy)

- **Built:** the clip inspector has a Speed tab with a speed curve graph:
  constant or curve, points to put down, drag and remove, Fastest and
  Slowest sliders, Smooth and Straight, and named presets (speed_ramp.rs,
  ui/inspector/speed-ramp.slint). Curves run from 1/16x to 16x.
- **Not built (owner's ask: an easy way to ramp a clip up or down):**
  - Cmd+R (Resolve's retime) with a retime bar over the clip on the timeline.
  - Drag a speed point or a segment on the clip itself, with the speed
    shown; one-click Ramp Up, Ramp Down, Ease In/Out on the clip's menu.
  - Speed keys at the playhead (add a point here, set speed from here).
  - Audio follows the ramp with pitch kept (a time-stretch), and the clip's
    length changes with it; show the new length while dragging.

## Patch 36 notes

- **SC8 (Built, unverified).** The scrub's sound has its own grains, 30 ms by
  default (the shuttle's stay 60 ms), and Settings has "Scrub sound detail":
  10, 20, 30, 45 or 60 ms. Shorter follows the hand more finely.
- **B13b (Built, unverified).** While a Bulge grip is held, the grip in hand
  stays most visible (75 percent), the box, ring and arrow fade to 30 percent
  (60 percent when the strength grip is the one held, so its arrow reads),
  and every other grip fades to 12 percent. The side and corner grips are
  five fixed fields, not a list, so holding one is not dropped when the
  overlay refreshes. The dots for other bulges are still a list and may drop
  a drag; check.
- **Retime (owner wants this to be great):** Cmd+R and speed ramps are to be
  designed together; see the Speed ramps section.

## Patch 37 notes

- **B16 (Built, unverified).** A clip's effect handles show after a press on
  the clip itself (the body, not an edge), a newly applied effect, or a pick in
  the effects panel or a grip. A press on an edge to trim it hides them, and
  they are never drawn while playing.

## Patch 38 notes

- **B17 (Built, unverified).** Mirrored/smeared edges in the Bulge. Causes found
  by reading the shader: a sink pushed points outwards by a plain multiplier,
  which folds the picture over itself where the fade is steep (a mirrored
  ring), and a sink (or a reach past the frame) draws from beyond the frame's
  edge, which the clamped sampler smears. Now a sink is the swell run
  backwards (found by bisection, so it cannot fold at any strength; at the
  middle it is still 1.8x at -100), and a point that would draw from outside
  the frame draws from itself over a 5 percent band. A swell never folded and
  never drew from outside (it draws from nearer the middle). If the owner
  still sees mirrored edges on a swell, get a screenshot with its settings.

## Patch 39 notes

- **B18 (Built, unverified).** The Bulge no longer holds the frame's own edge
  still (that was the rectangular frame the owner saw: a 6 percent band at the
  edge where the effect faded to nothing). A swell carries the picture off the
  screen; a sink's draw from past the edge still fades to the pixel's own
  (B17).
- **B19 (Built, unverified).** With an effect's grips out on the selected clip,
  a press on the preview that misses them does not move the picture. Escape
  puts the grips away (then it drags as before). Owner's other idea, undo
  bringing the grips back after a stray move, is not needed then.

## Patch 40 notes

- **B20 (Built, unverified).** A manifest param may give `slider_min` and
  `slider_max`, narrower than `min` and `max`: the slider covers the narrow
  run, and the number (typed, scrubbed or nudged) can go the whole way. The
  Bulge's Strength: slider -100 to 100, number -300 to 500. Only the effect
  rows (the Rail ones) take it; other rows use the full range.
- **N1 (Built, unverified).** In every number field, Shift with Left or Right
  steps the number ten steps, as Shift with Up or Down does.
- **B21 (Built, unverified).** The diagonal and side grips' cursors follow
  the way the box is turned: the cursor is the one nearest the line from the
  box's middle to the grip. (They were fixed to the unturned box.)

## To do: numbers that go past the slider (owner, 2026-12-04)

The Bulge's Strength now has a slider of -100 to 100 and a number of -300 to
500 (B20). Do the same for other effects, in a reasonable way:
- Go through the effect packages and, for each slider where more would be
  useful (blur size, glow, zoom, shake, speed, volume gain and the like), give it
  a wider `min`/`max` and a narrower `slider_min`/`slider_max`; keep the
  slider the range most people use, and the default inside it.
- Not every control: skip ones where past the slider means nothing (a
  percentage of 100, an angle that wraps, an opacity).
- Keep the keyframe graph and the preset values inside the wide range.
- Show when the number is past the slider (the slider's chip sits at the end
  and the number reads on, perhaps with the track's end lit differently), so
  it is clear why the slider is not moving.
- Make the Adjust panel and the clip's Layer fields (scale, volume) follow the
  same rule where it fits.
- A check in the manifest loader that the slider range lies inside min and max.

## Scratch recorder, design (2026-12-04; supersedes SC2 where they differ)

- **SC8 (where).** A Scratch panel in the right-hand panel (a tab beside
  Layer, Adjust and Effects, shown for a selected video clip), not an effect and
  not on the timeline: a small preview of the clip at the jog pad's position, a
  jog pad, Record, Play back, Clear, a Feel (sensitivity) slider, a position-over-
  time graph, and Add to timeline.
- **SC9 (what is captured).** The path, not a picture: samples of (time, position
  in the clip, finger down or up) taken as the pad is dragged, relative motion
  (sideways distance times Feel), with the finger-up stretches marked silent and
  still-finger stretches marked as holds.
- **SC10 (the end clip).** A normal linked video and audio clip, baked from the
  path, with the recipe kept beside it so it can be reopened and re-baked. Baked
  rather than a live speed curve because the engine's speed curves cannot go
  backward or hold (they are monotone); a baked clip plays, sounds and exports
  the same everywhere with no engine change.
  - Picture: for each output frame time, the source frame at the path's position
    (the nearest frame, as the preview showed it), written as a high-quality cache
    file at the project's frame rate.
  - Sound: what was heard is what is kept: the recording takes the sound the
    scrub engine played, in time with the path; a re-bake renders the same engine
    offline from the path (holds repeat the slice, finger-up is silent).
  - Lands where the playhead was when recording began, on the first row with room,
    named Scratch; the original is untouched.
- **SC11 (the graph).** Drawn live while recording and editable afterwards
  (drag a point, flatten a stretch into a hold, clear a stretch); an edit re-bakes.
- **SC12 (build order).** 1: the panel, the jog pad, path capture, live sound and
  the graph (no clip made yet). 2: bake picture and sound and add to the timeline.
  3: graph editing and reopening a recipe.

- **SC13 (Scratch is solo).** The recorder plays only the selected clip's own
  sound and picture, never the rest of the timeline: a hold repeats that clip's
  own slice only. It works on one selected video clip (a single continuous clip,
  not a compound or a multi-selection); the Scratch tab shows only then.
- **SC14 (clicks stay silent).** Clicking the ruler or timeline stays silent
  as now; sound while dragging is the scrub setting; the recorder always has sound.
- **SC15 (where, as mocked).** A fourth tab after Effects (Layer, Adjust,
  Effects, Scratch). Two layouts were mocked: A Compact (preview, pad, graph) and
  B Deck (preview with speed readout, round jog platter, graph); owner to pick.

- **SC16 (layout chosen: A, Compact).** Owner picked A with Clear on the left and
  Record on the right, above the pad. Feel is renamed Reach and shown as "pad =
  N s" (how much of the clip one pad-width covers). Scrub grain default 30 ms
  (20 ms sounded buzzy). Three iterations mocked: A1 clean, A2 curve drawn on the
  pad with a clip-range strip, A3 the recording state (red outline, Stop,
  Add to timeline dimmed).

- **SC17 (the flow, owner's idea, agreed 2026-12-04).**
  1. **Cue:** a small playhead strip under the panel's preview (also the clip-range
     strip of mock A2). Dragging it moves the position and plays the sound while
     dragging, as the scrub does, to find the spot. It starts where the main
     playhead is, if that is inside the clip, else at the start.
  2. **Record:** tapping Record starts the take's clock. The take begins at the first
     touch of the drag area, and idle time before it and after the last touch is
     trimmed off, so there is no dead time. It goes on until Stop, or Add to
     timeline (which stops it and adds). Fingers may lift and return any number of
     times; lifted is silent, still is a hold.
  3. **During a take** the strip is a read-out only (it follows the pad).
  4. **After Stop:** Play back runs the take (picture and sound) for review; Clear
     throws it away (left button); Add to timeline lays the baked clip (may be
     used more than once); recording again starts a new take from the cue.

- **SC18 (amends SC17, 2026-12-04).** Finding your place is never recorded: before
  Record is tapped, the cue strip and the pad both only move the position (with
  sound), and a Play button plays the clip from the cue at normal speed. Tapping
  Record arms the take (the pad's outline goes red, the button reads Stop); the
  take begins at the first touch of the pad after that, and idle stretches at
  either end are trimmed. Stop (or Add to timeline) ends it, and nothing plays by
  itself. After a take, Play plays the take, picture and sound; with no take it
  plays the clip from the cue. Clear throws the take away.
  Buttons: Clear (left), Play (middle), Record or Stop (right), above the pad.

- **SC19 (amends SC17 and SC18, 2026-12-04).** A take starts when Record is
  tapped, not at the first touch, and nothing is trimmed from its start: the owner
  does not know how much footage is needed before the scratch begins, so the
  picture and sound before the first touch are kept (the cued frame held, silent
  until the first touch). The cue has a Play button and J, K, L for finding the
  place (before Record); during a take only the pad is used.

## Patch 41 notes

- **B22 (Built, unverified; revised in patch 42).** The Bulge lies inside the
  oval its box holds and nowhere outside it: softness is 0 to 100 only (0 a hard
  cut-out, 100 a lens with no flat middle; the old fade, inner = 1 - softness,
  rim = 1), default 70 for a new Bulge (smooth, not hard, not too soft; the Twirl
  stays 50). The earlier extension past 100 (reach beyond the rim) is gone: it is
  what made the effect run far past the handles. Strength: slider -100 to 100,
  number -300 to 500 (a plain straight pull to 100, growing past it). A point
  that would draw from beyond the frame's edge (a big sink) is transparent, not a
  smeared edge. The preview draws the box, the rim oval (where the effect ends)
  and the inner ring (where full strength ends).

- **B23 (Built, unverified; patch 43).** A Bulge or Twirl added to a clip starts
  as a circle, 50% of the frame's shorter side across (so 540 px on 1080p, in
  any aspect or orientation), centred. Width and height are each a percent of
  their own side, so the two are set to equal pixels at the moment it is added
  (`bulges::start_round`); each can then be changed alone by its grip or number.
  Only the size grips stay as they are at any strength: the strength grip is
  the one that answers to strength. To do: strength grip marker past the
  slider's end (beyond 100 / -100). A Bulge laid as a layer (not on a clip)
  still starts at the package's 30 x 30; make that round too.

## Saving (patch 44, built, unverified)
- **V1.** Cmd+S is the real save: it writes the project file and removes the
  recovery copy. By default nothing else writes the project file.
- **V2.** While changes wait for a Save, a recovery copy (`project.recovery.concat`,
  beside the project) is written every N minutes (setting, 1/2/3/5/10, default 5),
  counted from the first change after the last write. Save and a project's close
  remove it.
- **V3.** After a crash, opening the project finds a recovery copy newer than the
  file and asks: Restore / Discard / Later. Restore keeps the old file beside the
  project as `project.before-restore.concat`.
- **V4.** Closing (window button, system close, Close Window, Close Project) with
  unsaved changes asks Save / Don't Save / Cancel. Don't Save drops the recovery
  copy too. Cancel keeps the project open.
- **V5.** Setting "Save after every change" restores the old behaviour (project file
  rewritten about 1.5 s after each change); no questions are asked on close.
- **V6.** Quit for an update or restart asks the same question (the new build
  starts after the answer). Cmd+Q on a Mac is bound to the same Close Window
  route; if the system's own Quit takes it first, or the Dock's Quit is used, the
  app cannot ask: the changes go into the recovery copy and the project file is
  left as the last Save made it. Opening another project from inside an open one
  does the same. Nothing is lost on any route.

## Scratch step 1 (patch 45, built, unverified)
- A fourth tab, Scratch, on a video clip with sound (last tab). One selected
  video clip; a take belongs to its clip and is not shown on another.
- Cue strip (the clip's length, small playhead; drag to find the place, with sound;
  J/K/L work as everywhere). Clear (left), Play (middle), Record / Stop (right)
  above the pad. Pad: drag to move picture and sound, relative to where the
  finger lands; Reach slider (0.25 to 20 s of clip across the pad, default 2,
  shown "pad = N s"). Record begins the take at once, nothing trimmed (SC19);
  Stop ends it, nothing plays by itself. Play replays the take (hand and sound);
  with no take it plays the clip from the cue.
- Sound is heard live through the scrub engine at the scrub-sound detail setting,
  whatever the timeline's own scrub-audio setting says. With a finger on the pad
  the sound goes on at rest (repeating what is under the hand) and stops the
  moment it lifts; the cue strip sounds only while it moves.
- Solo (sound): while the pad, the cue strip, Record or a replay has the hand,
  the engine is given only the scratched clip's sound (clips with the same start
  and length, so a detached linked sound comes with it); the timeline's own sound
  returns when the hand is off. The other lanes' pictures still show (picture
  solo is not built).
- Record moves a playhead outside the clip to the clip's start first.
- To do: solo (only that clip's sound and picture while scratching), baking a take
  into a linked clip, editing the curve, reopening a recipe, J/K/L tied to the cue.

## Scratch bake plan (step 2, not built)
- Picture: one new file rendered through the export renderer with a general
  time map on the clip (timeline second -> source second, from the take, held
  at the clip's ends) instead of a speed curve, which can only run forward.
- Sound: the take's grains rendered offline (`grain::GrainPlayer` is pure; it
  reads the clip's decoded sound through a function of time) at the same grain
  length as live, written as a sound file, so the baked clip sounds as it did.
- Both go into the project's bin and onto the timeline as a linked
  video + audio pair in place of the scratched clip's span; the take (the path,
  Reach, grain length) is stored with the clip as its recipe for re-baking.
- Touches concat-core (the clip's source-time), concat-export and a render job;
  best started once the current patches are known to compile.

## Patch 48 (built, unverified)
- **H1.** With a Bulge's grips out on the selected clip or layer, a press anywhere
  inside the box they draw (turned as the box is turned) moves the Bulge, like
  its middle grip, and never reaches the picture or clip underneath
  (`bulges::fx_inside`, called first in `stage_pressed`). A press outside the
  box behaves as before. To do: the same for a mask's shape.
- **H2.** Handle look "dark glass": outlines are a charcoal line (1.3 px, 85%)
  over a wide white edge (2.6 px, 35%); grips stay the accent green with a dark
  ring. Alternative kept in mind: black line with a white shadow a little below.
- **M1.** The library pane's pages are all in view, in two rows of one-line chips
  (mark beside the word): Media, Audio, Text, Captions, Stickers, Transitions /
  Effects, Filters, Adjustments, Templates. No scrolling the strip. The header
  is 74 px, taller than the other panes' 52 px.
- **M2 (to do).** A mask leaving the frame and coming back: a short fade (about 4
  frames) at the crossing, and/or a minimum 2-3 px edge softness; asked which.

### Patch 49 notes
- M3 Soft centre magnet: dragging a Bulge by Move snaps its centre to the picture centre (50%) when within 0.8%. Bulge only; mask move has no magnet yet.
- M4 Bulge lives in the Distort category, so it appears on the "Distortion & Glitch" shelf and on "Optical & Lens" (test-covered).
- M5 Library tab layout: undecided (one-row icons, shrink-to-fit, left rail, or two rows). Handle style: undecided (dark glass built; alternatives mocked).

### Patch 50 notes (bake, first slice)
- B1. `concat-core/src/timemap.rs`: `TimeMap`, source second as a function of clip
  second, piecewise straight, held at the ends; can stop, run backward and jump
  (a speed curve cannot). Tested standalone (5 tests pass).
- B2. `ScratchState::time_map(origin)` turns a take into a `TimeMap`. Unused until the
  renderer and the offline sound render read it (next slices of the bake plan).
- Decisions pending from mockups: side panel (C variations / A–D), handle style
  (neutral, no green; pro-style set drawn), mask fade at screen edge.

### Patch 51 notes
- **L1 Library left rail (built, uncompiled).** The library pane's pages are a column down the
  left (156 px): mark + word a row, 38 px high, a hairline between the content pages
  (Media … Stickers) and the effect pages (Transitions … Templates). The current page: 3 px
  accent bar on the edge, a wash of the accent fading to nothing, accent mark, bold word
  (variation "C1"). The header stays 52 px (same edge as the other panes) and shows the
  current page's name with the pane switcher at its right. `LibraryTab` has a `rail` mode;
  `StripEnd` and the compact/two-row modes are now unused.
- **L2 Handle look: pending.** Chosen direction: "style 1" (hairline white, tight shadow,
  dashed inner ring, centre cross, dot grips) with accent grips; brightness variations drawn,
  one to pick. Not built yet.
- **B3 Renderer reads a time map (built; core compiled and tested standalone).**
  `Clip.time_map: Option<TimeMap>` (concat-core): when set, picture source time is
  `source_start + map(time - start)`, `is_paced()` is false so every frame is sought by its
  own source time (the path reversed and curved clips already use). `ExportClip.time_map`
  `Vec<(clip second, source second)>` (serde default empty) is turned into it in
  `resolve.rs`; held stand-ins clear it. concat-core: 103 tests pass compiled alone.
- **B4 (corrected).** The document model does not change: a baked scratch is made into
  *new media files* (picture and sound) and placed as an ordinary linked pair, so nothing
  in the project format learns of back-and-forth time. The recipe lives in a sidecar file
  beside the baked files (B6).

### Patch 52 notes (bake, holistic order)
The bake, end to end, in the order it is built. Each step stands on the one before.
1. **Time map** (done, tested): `concat_core::TimeMap`, `Clip.time_map`, `ExportClip.time_map`.
2. **Sound render** (done, tested standalone, 11 host tests pass): `concat-host/src/scratch_render.rs`,
   the live pad's own grains run offline over decoded sound at the take's map, with the same
   stopped-hand silence (rate below 0.002 and no finger) and 15 ms fades. `Sound::at` reads
   decoded samples (linear, silence outside the file).
3. **Recipe** (done): `scratch_recipe.rs`, JSON sidecar `{media, source_start, reach, grain_ms,
   take[{at, place, down}]}`; `map()` and `held()` feed the sound render and the picture.
4. **Picture render** (next): one export of the footage over the take's length with
   `ExportClip.time_map` set, written into the project's `scratch/` folder.
5. **Sound file** (next): decode the clip's audio, `scratch_render::render`, write a WAV beside it.
6. **Place** (next): import both into the bin, put them on the timeline as a linked
   video + audio pair over the scratched clip's span (or on a free track), recipe beside them.
7. **Bake button + progress** in the Scratch tab; **Re-bake** from the recipe; J/K/L to cue.
- **B6.** The sidecar is the recipe; the baked files are normal media, so they export,
  copy and relink like any other.
- **L2 (built).** Handle look = quiet line, bright grips: a 1 px white hairline at 45% over
  a soft dark line 2 px, 1 px lower (stands in for the shadow); grips 10 px (13 px for the
  rotation grip) in the accent with a soft dark ring. Applies to mask and effect outlines.

### Patch 53 notes (bake, steps 4-7 built, uncompiled)
- **B7 Files.** A bake writes `<project>/scratch/scratch N.mov` (picture and sound together; QuickTime
  because it holds the sound as it is, uncompressed) and `scratch N.scratch.json` (the recipe).
  The picture (`.scratch N.picture.mp4`) and sound (`.scratch N.sound.wav`) are made apart and
  joined by `concat_media::audio::mux` (streams copied), then removed. A bake that stops or fails
  removes everything it wrote.
- **B8 Picture** (`scratch_bake::picture_request`): the footage over the take's length, project size
  and rate, H.264 crf 18, no sound, `ExportClip.time_map` = the take. **Sound** (`sound_of`): the
  footage's audio decoded 0.5 s either side of where the hand went, read through the live grains.
- **B9 Placing.** Scratch tab "Bake to clip" (needs a take, not recording): on the export lane; when
  done the file goes in the bin and is placed at the scratched clip's start on the first free lane
  (so above it), selected, as ordinary footage with sound (the usual linked pair). The scratched clip
  is untouched. A clip with a speed curve is refused with a message (constant speed is multiplied in).
- **B10 To do.** Progress and Cancel for the bake; Re-bake from the recipe (open the sidecar, change
  the take); "replace the original" as an option; J/K/L tied to the cue; picture solo.

### Patch 54 notes
- **V7 Reopen where you were.** A project remembers its playhead and the timeline's scroll and
  zoom, and opens there. Kept in the app's settings (`projectViews`, by project folder, newest
  200), not in the project file, so the file format and a shared project are untouched. Written
  when the project is saved and when it is closed or the app quits (including the unasked
  Cmd+Q route); read after the project opens (`Studio::restore_view`), the playhead clamped to
  the cut's length. Not yet remembered: selection, track heights and locks, panel zoom.
- **L3 Rail fits the pane.** All ten pages must be in view on the library rail: a row is 38 px when
  the pane is tall enough and shrinks to 26 px when it is short (`row-h`), and the rail scrolls only
  if even that is not enough. (A short pane had cut off Effects and the pages below it.)
- **T6 Trim several at once.** With more than one clip selected, pulling an edge of one of them
  pulls the same edge of every selected clip (on any row) by the same amount; the amount is what
  the clip with the least room can take (neighbours, footage, shortest clip), so the edges stay
  level. It used to move the clips instead (`clip_pressed` only trimmed a lone selection). Head
  or tail, magnetic as set, one undo step. Locked lanes' clips stay out. (Built, uncompiled.)

### Patch 56 notes
- **H1 Home button.** A house in the title strip, right after the traffic lights (and before File,
  Edit, View): one click goes back to the start screen, the same as File > Close project (the
  project is saved first; a failed save keeps it open). Shown whenever a project is open; not on
  the start screen. New `Glyph.home` (lucide "house") and `TitleBar.home()`.
- **H2 The Mac menu bar (plan, not built).** Slint's `MenuBar` puts the menus at the top of the
  screen on macOS (built on muda, since Slint 1.10); on Windows and Linux Slint draws it in the
  window. Plan: build one `MenuBar` from the same list `Studio::menu_bar` already makes, send its
  `activated` to `app-menu-selected`, and on macOS drop the in-window File/Edit/View (the home button
  and Export stay). Do it as its own patch: it changes how every shortcut is routed, and Cmd+Q,
  Hide and Services come with the system's own app menu.
- **B11 Bulge first frame (not found yet).** With Bulge on a clip, the first frame of a clip is
  said to draw without the Bulge and the next with it. Read end to end: the clip's chain is found
  for every frame (`chains` by clip id), the pass's strength does not depend on clip time
  (`effect.wgsl` reads none; `params_at(0)` is the stored value), the pipeline compiles on first use
  (`shader()` is synchronous), and the pool's texture hand-over resets what a texture holds. Nothing
  in that path makes a first frame different. So there is now a trace: start the app with
  `LYNXCUT_TRACE=1 cargo dev` and the terminal prints, for every monitor frame, each layer's clip,
  its start, the source time and size, whether the chain exists, the effect and its numbers; and for
  every pass, whether the device drew it (or why not). Play across one cut with Bulge on both clips
  and send the lines around the cut.

### Patch 57 notes
- **K1 Keys after an app switch.** Slint knows a modifier only from the presses and releases it is
  sent. Cmd+Tab sends the press of Cmd and the release goes to the other app, so on return every key
  read as Cmd+key: Space and the arrows matched nothing (`keymap::chord` binds `ctrl+space`, not
  `space`). The window now lets go of every modifier when it loses the front and when it gets it back
  (`platform::release_modifiers`, on winit's `Focused`), and the editor's Option flag is cleared. On
  return, a button, slider or switch left holding the focus gives it back to the scope that runs the
  shortcuts; a field with a caret keeps it, since a person who went to copy a name is coming back to
  paste it. (Built, uncompiled; not reproduced here.)
- **E1 Stretch Line is grabbed from its line and strip.** A press on the line (its whole length, a
  14 px grab either side of it) or in the strip it stretches moves the effect and never selects the
  clip under it. It was a Bulge-only rule (`fx_inside`); it is now `FxFrame::contains` for every kind.
- **E2 Zoom Blur and Lens Flare have a place on the picture.** Each has one point, `x` and `y`: a
  ring and a grip at it, a press inside the ring (7% of the frame's short side) moves it. New
  `FxFrame::Point`; the overlay hides the width and height grips for it (`fx-kind == 2`). The rule for
  any effect from here: if it has a place, it has a grip, and its box is not a hole in the picture.
- **M6 Effects that work inside a mask.** A picture effect can be told to work only inside one of
  the clip's masks: in the effect's row, "Works inside" - Whole picture, or Mask 1, 2 ... This is the
  document's own `Effect.mask`, which the file format already held and nothing drew. Picking a mask
  makes it a mask that cuts nothing (mode None) if it was cutting, so the picture stays whole and the
  mask only marks the place; the grips on the picture move it as always. Removing a mask unties its
  effects (a tie to a mask that is gone is a fault the document refuses).
  How it is drawn (`flatten::inside_masks`): the effect is on a second clip of the same footage, one
  place above the first in the stack, cut to the mask, with no sound, no background and no cut-in, and
  with the clip's other effects too; the first clip keeps the rest. Each lane now takes two places in
  the stack, the second the one for what works inside a mask. Rules: a masked effect works on the
  picture after the clip's other effects, whatever its place in the chain; where the clip has masks
  that cut, the effect is inside those too. Known limits: across a transition the masked copy does not
  take part (it shows at once at the cut); effect clips on the effects lane cannot be masked yet (that
  wants the compositor to draw a treatment through a matte); no keyframing of the choice.
- **B12 Bulge first frame.** Still the trace (patch 56). Nothing new found.

## Patch 58

- **S1. A component nothing uses is removed.** `StripEnd` in the media pane
  (one end of a page strip) was left behind when the strip went; Slint warns
  "Component is neither used nor exported" for every such component, and a
  warning in the build output hides the line that matters. Dead components go
  when what used them goes.
- **B12. Bulge on the first frame of a clip - still open.** It is lost in
  playback and in an export, never on a frame stopped on. Read so far and
  cleared: the pass values (`passes_at`), the pipelined `submit`/`collect`,
  the per-pass uniform writes, the pooled textures and the staging buffers.
  What is left is a trace: with `LYNXCUT_TRACE=1` the monitor and the GPU say
  per frame what the plan held (`[trace] t ...`) and what was drawn
  (`[trace] gpu: ... drawn`). A first frame with a plan line and no `drawn`
  line means the compositor dropped the pass; one with neither means the plan
  had no effect on that frame. Preview and export must agree, so this stays
  at the top of the list until it is found.

## Patch 59

- **S2. A new clip's id is a string in the selection.** The Scratch bake put
  the clip it had just made into `selection` as the document's own id type;
  the selection holds text. Fixed where it was found (`scratch.rs`). The rest
  of the bake path was read against the signatures it calls - the recipe, the
  bake, the export worker, the bin and the clip commands - and agrees.

## Patch 60

- **P1. What is placed opens in the inspector.** A drop on the lanes, or a
  library card added at the playhead, that makes an effect, filter,
  adjustment, transition, sound layer, title or figure goes the way a look
  put on a chain already went: the inspector is told which page the knobs
  are on (an effect or filter layer: Effects; an adjustment: Adjust; a
  transition: Layer; a sound layer: its sound effects; a title or figure:
  its own), and the inspector pane is put back in the dock if it had been
  closed, beside the largest seat as the Keyframes pane is by a key mark.
  Footage and pictures bring nothing: their panel is the one already up.
  Not in the compact dock or on a phone, where the panes are a switch apart.
- **H2. A clip a few frames wide is not all edge.** The edge grab (6px a
  side) is now no more than a third of the clip, so its middle is always its
  body. At a wide zoom a short clip was edge from end to end; every press on
  it was a trim, and a trim press does not bring the effect handles out
  (`handles_shown = edge < 0`), which is why they appeared only after zooming
  in and clicking again. Handles still show only while the playhead is on the
  clip: an effect is not live anywhere else.
- **B12. Effect one frame off while playing - still open.** What the read of
  the playback path found: the picture and every effect on it are worked out
  from one instant (`preview_sources_of`: one `quantise`, one `plan_frame`,
  the treatments' `covers` at the same `time`), and a paused frame and a
  playing one ask the same function; playback asks for each frame as the
  audio clock enters it (8 ms timer, `shown_time` floors). So the frame
  itself cannot disagree with the clip's edges; if the effect looks a frame
  long or late, either that composed frame is wrong (then the trace shows it
  below) or the picture arrives a frame after the playhead has moved on
  (the monitor draws on the event loop after a worker decodes it). The
  trace now adds, per frame asked for, the playhead and the instant shown
  (`[trace] ask`), and per frame drawn every effect-layer clip's span and
  whether it was live (`[trace] t ... treatments`), beside the pass lines.
  Two runs side by side - stepping across the cut, then playing across it -
  show which. Until then no change is made to the timing, since a guess
  there moves every frame.

## Patch 61

- **S3. Trim preview helpers.** The edge-drag preview in `gestures.rs` called
  `shared_trim` and `trim_command`, which were never written (E0599 at
  build). Both now exist: `trim_command` makes the trim of one or several
  clips by a delta (batch for several, magnetic ripple per prefs);
  `shared_trim` tries each clip alone on the document and keeps the least
  change any of them can take, so grouped edges stay level.
- Option-drag on a clip already duplicates (the press reads Option); the
  idea of Option-drag on a preview Bulge handle was dropped: a second bulge
  is its own clip, made by duplicating the first.

- **R1. One roadmap.** `docs/ROADMAP.md` is the single list of what is open,
  planned, built (unverified) and verified. Every patch updates it in the same
  zip; this file keeps the reasons and the history.
- **S4.** The trim helpers take and give `f32` seconds, as the drag's own
  numbers are (patch 62 build error, E0308).

## Patch 64

- **E3. Press inside an effect to take it.** An effect with grips (Bulge,
  Stretch Line, the point effects) is moved by a press anywhere inside the
  box it draws, even when its clip is not selected: the press selects the
  clip, brings the grips out, and starts the move (`Studio::effect_under`,
  tried in `stage_pressed` after the selected clip's own box). One
  top-down walk of the stack: at each clip its effect box, then its own
  picture; the first hit wins, so a picture above an effect covers it (a
  press there takes the picture, as on screen), and a clip's newest effect
  comes first. Not
  while playing, not on a locked or hidden lane, and not on a clip whose
  grips were put away with Escape, so Escape still frees the picture to drag.
  Rule from here: any new effect with a place gets this by having grips; no
  per-effect code. A masks's shape is not covered yet.

## Patch 66

- **L8. One navigation column in the library pane.** The page rail (156 px)
  and the category sidebar (104 px) are one column. Every page is one line
  (mark, name, chevron); under the page being browsed hang its categories.
  Three levels, told apart by weight, size and tone, not boxes: the page
  (12 px, medium or bold, bright), a category or a group heading (11 px,
  softer, one guide line in), and the items of a group (11 px, dimmer, two
  guide lines in: Generated -> Speech, Voices -> Styles, Video effects ->
  a shelf). The current one at each level is lit. A group heading that only
  repeated its page's name (Media, Text, Captions, Stickers, Transitions,
  Filters, Adjustments, Templates) is gone, so those pages' categories sit
  straight under the page. Groups that name something else (Generated,
  Sounds, Voices, Video effects, Audio effects) stay, and still fold.
- The column is 156 px at the start and is dragged by its right edge (floor
  120 px, at most half the pane), the same divider the sidebar had. A name
  that does not fit is cut with an ellipsis and says itself in full on
  hover (`Tip`, only while cut).
- Row sizes: page 30 px, category 24 px, group heading 26 px. The spacing
  slider in the design mock-up was to find these; "Default" was chosen.
- One column, one scroll: it scrolls only when a page's categories are taller
  than the pane. Not built: pinned page names while scrolling, and the
  fold-to-icons button (the mock-up's third pane); both are on the roadmap.
- Removed: `rail-w`, `row-h`, `sidebar-w`, `min-sidebar`, `sidebar`, and the
  `*-open` flags of the headings that went; the Captions jump no longer sets
  `captions-open` (it only turns to the page).

## Patch 67

- **L9. Rows remember their size, per project.** Each row's size setting, a
  dragged height and its lock are kept with the project's place (the same
  settings entry that keeps the playhead, scroll and zoom, `ProjectView.rows`),
  written on Save, autosave and close, and put back when the project opens.
  Rows are matched by lane id; one that no longer exists is skipped. Only rows
  that differ from the plain default are written. Not kept inside the project
  file, so a project moved to another computer opens with plain rows.
  A new project starts with every row at its plain (Auto) size. To do, if
  wanted: a "use these row sizes for new projects" default, and the zone
  layout of L1/L2.
- **L10. The library column's width is remembered** between sessions with
  the dock layout (Settings > General's "remember layout"): kept 600 ms after
  the divider is let go (`SavedLayout.library_nav`), restored at start. 156 px
  if never dragged; 120 px floor.
- **L11. Tap the current page to fold its categories.** The page's chevron
  points down while its categories show; a tap on its row folds them away (the
  page's cards stay), a tap again, another page, or a jump to a page opens
  them. Replaces the idea of pinned page names: with the categories folded the
  pages are all in view without scrolling.
- **Decided against:** the fold-to-icons rail (the mock-up's third pane); the
  column stays one width, dragged.

## Sound board (agreed 2026-12-04, not built)

What the owner asked: a place for sound effects the user adds, kept in a
folder of their choosing, with import and export of the whole list or part of
it, and a button to show the folder in the Finder.

Reading the code first: the Audio page's **Mine** shelf already is this - a
library in the app's data folder (`AppDirs::library()/audio`, `library.json`
index, copy-in on import or drop, play, drag to the lanes, plus, remove, and a
`category` field "kept for the day the shelf offers categories of one's own",
`concat-host/src/sounds.rs`). So the Sound board is that shelf grown, not a
second place for the same thing.

- **SB1. Name and categories.** Mine becomes "Sound board" (Audio > Sound
  board in the library column). Categories are the folders inside the board
  folder: All, then one row per folder that holds a sound. None are premade and
  none show empty; a user who makes a `Whoosh` folder gets a Whoosh row.
  (Replaces the earlier plan of a `category` field.)
- **SB2. Folder.** (Built, patch 68: Choose folder..., Show folder, Export,
  Import folder on the page itself rather than in Settings.) Default stays the app's data folder (not the install
  folder, which an update replaces). Settings gets "Sound board folder":
  Choose..., and Show in Finder (`opener`, already a dependency). Choosing a
  folder that already holds a `library.json` uses it as it is (a Dropbox or
  second drive works); otherwise it offers to move the sounds over.
- **SB3. Export.** A button on the shelf: All, one category, or the sounds
  picked. It writes a plain folder - the sound files and a small
  `soundboard.json` (names, categories, lengths) - no archive format, since
  the build has no zip crate and Finder zips a folder in one click.
- **SB4. Import.** Pick such a folder, or any folder of sound files: files are
  copied in, names and categories kept when the json is there, a sound already
  in the board (same name and length) is skipped and counted.
- **SB5. Picking sounds** (for a partial export, and for delete): cards get
  a Cmd/Shift-click selection like the media bin's.
- Not in this: the built-in "Concat" shelf stays hidden until our own sounds
  exist (separate decision: a starter pack of CC0 sounds); sharing between
  people beyond the folder; licence fields.

## Retime mode (agreed, not built)

- **RT1.** Select a clip and press Cmd+R: the clip enters retime mode (shown on
  the clip). Press again, or Escape, to leave.
- **RT2.** In retime mode, dragging a clip edge from its upper half shows a
  retime cursor and changes the speed (the edge moves, the content stretches).
  Dragging from the lower half of the edge trims as usual.
- **RT3.** Resolve-style speed ramps come after this; preview and export must
  agree on the result.
- **RT4. Cue.** A clip in retime mode is marked: a coloured edge and a small
  "R" badge with its speed. Leaving the mode (Cmd+R on the selected clip, or
  Escape) removes the mark but keeps the speed; any clip not at 100% keeps a
  quiet speed badge, so a retimed clip is always recognisable.

## Library column: titles stay put (agreed direction, not built)

- **L12.** Opening a page must not move the title the user just pressed. Keep
  the pressed row at the same height on screen (the column's scroll position is
  adjusted by however far the rows above it changed), and open one page at a
  time so rows above never grow while the user is navigating.
- **L12 built (patch 71, uncompiled).** Mode B: pressing a page below the open
  one scrolls the column back by the closed page's height (`go`, `open-h`,
  `PaneScroll.shift`), and the column ends in a screen of blank space so there
  is always room. Chosen by the user from the mock-up.
- **Cut jumps.** Next/previous cut, Home and End bring an off-screen playhead
  to the middle of the lanes (`keep_in_view`); playback still pages as before.

## Mac menu bar (H2) - built in patch 73, uncompiled, not yet tried

- On macOS `App.native-menu` is true and a Slint `MenuBar` (File, Edit, View) stands in for the
  strip's three labels, which the title bar then leaves out; the home button, panel picker and
  Settings stay. Elsewhere nothing changes: no `MenuBar`, the strip's menus as before.
- The rows come from the same `Studio::menu_for(index)` the strip's menus use, so labels, checks
  and enabled state cannot drift apart. Each menu is cut into its three runs (the in-window menus
  rule them off), published as nine models (`menu-file-0` ... `menu-view-2`) with `sync`, which
  writes only rows that changed. `MenuBar` takes static `MenuSeparator`s between the runs.
- Every row activates `app-menu-selected(id)`, the one door the strip's menus and the shortcuts use.
- No project open: every row but Open and Settings is disabled.
- Not done, by choice: key hints in the native rows. Slint's `MenuItem.shortcut` takes a compile-time
  key; the keymap is the user's to rebind. Keys keep working through the app's own routing, and no
  native shortcut is set, so nothing is handled twice.
- Risks to check on a Mac: (1) Cmd+Q from the system's own app menu may quit without the app's
  save-on-close path (the Cmd+Q KeyBinding goes to "close-window"); (2) a checkable row toggling
  itself before Rust republishes; (3) Hide / Services / the app name in the first menu are the
  system's and say what the bundle says.

## Retime, as built (patch 79, uncompiled)
- Cmd+R toggles retime mode on the one selected clip; a clip with a speed curve says to use the
  Speed tab. The mode is a session state (not saved in the project); the speed itself is saved.
- In the mode, the upper half of a clip's edges has its own cursor and pulls the speed: the
  source the clip shows stays, its length follows the pointer, held to the room before the next
  clip on the lane (RT6), to 1/60 s, and to 1/16x..16x. Pulling the start edge keeps the end
  fixed (a move plus the speed change, one undo step). The lower half trims as before.
- A clip with a speed other than 100% shows a quiet badge outside the mode.

## Retime decisions (user, 2026-12-04)
- **RT5.** Cmd+R works on one selected clip. With several selected it is ignored.
- **RT6.** A retime drag that meets the next clip stops there, Magnetic or not. The user clears
  that clip, or moves the first to a clear row, to go on. (Replaces the idea of pushing clips along.)

## Quitting with unsaved changes (patch 74, uncompiled)
- Cmd+Q and the Dock's Quit are the system's: muda's app menu has a predefined Quit that ends the
  process, and there is no hook to refuse it. So in the loop-ending hook, with changes no Save has
  written (and the setting not saving every change), a system dialog asks "Save changes to X
  before quitting?" Yes saves; No keeps the changes in the recovery copy offered at the next
  open. There is no Cancel, because the quit is already under way. File > Close project, Cmd+W
  and the window's close button still use the in-app sheet, which does have Cancel.

## Preview quality (user, 2026-12-04; patch 76, uncompiled)
- **Q1.** The monitor's quality (Full/Half/Quarter) is remembered across sessions as one setting
  (`Preferences.monitor_quality`), the last tier picked. A timeline with no choice of its own opens
  on it; Full when nothing was ever picked (it was Half). Each timeline still keeps its own choice
  for the session. Not stored in the project file: it is the machine's trade, not the document's.
- **Q2.** The default depends on the frame: a timeline 4K or larger (long side 3000 px or more)
  opens on Half until a tier is picked for that size class; smaller ones open on Full. The
  last pick is remembered per class (`monitor_quality`, `monitor_quality_uhd`).

## Transition scrubbing (idea, not built)
- **TS1.** Hovering a transition card left to right scrubs the real transition, not the looping
  placeholder sweep the card draws now (`sweep` in media-pane.slint). Plan: render each transition
  once, over two sample pictures, into a short strip of frames (cached), and let the pointer's x
  pick the frame.
- **TS2.** Optional second step: while a card is hovered, the monitor shows that transition between
  the clip under the playhead and the next one.

## Transition scrub (TS1 built, patch 78, uncompiled)
- A transition's card now has a strip beside it: 12 frames side by side (`SCRUB_STEPS`), drawn by
  the card painter with the same `Catalogue::transition_pass` and compositor `combine` that export
  and the timeline use for a placed transition (concat-export/src/lib.rs), at progress 0 to 1 over
  the sample picture and its turned copy. Kept as `<id>~strip-<print>.jpg` in the cards folder,
  swept by `prune` with the cards.
- On the shelf, hovering a transition card and moving left to right shows frame by frame: left edge
  is all the outgoing picture, right edge all the incoming one. A card with no strip yet (not drawn,
  or a software adapter, where no cards are drawn) keeps the old looping sweep.
- It shows the package's defaults (and its `[card]` knobs), not the values of one already placed.
- Strips are not in the shipped card set (`scripts/bundle-cards.sh`): they are drawn on the user's
  GPU the first time, then kept.
- TS2 (monitor preview from the hovered card) is still an idea.

## Volume keys on the clip (patch 82, uncompiled)
- The dots are the clip's own `sound.volume` keys, so the inspector, preview and export read the same
  ones. With keys the line is the curve through them and the whole-line drag is off (it used to write a
  key at the playhead); with none it is the old line.
- Option-click anywhere on a sound clip (no drag) adds a key at the line's value there. Option-drag
  still copies the clip.
- Eases offered: straight, ease in-out, ease in, ease out. A key's ease is how the line arrives at it
  from the key before, so the first key has none. Hold (a step) needs engine support and is not offered.
- A key keeps its order: it cannot be dragged past its neighbours or the clip's ends.
- Patch 83: Shift-click picks more dots (a ring); dragging one picked dot moves all of them by the same
  time and level, held so none crosses a neighbour that stays, the clip's ends, silence or double.
  A press that misses every dot lets go of the picked ones. The waveform is drawn already scaled by
  the keys (the lane's own gain goes to unity when the volume has keys).
- Patch 84 (replaces the neighbour limit above): a dragged dot may cross other dots and land where it
  is let go; the line re-orders at once, and a dot left within a hair of a landed one makes way for
  it. A dot (or picked group) may be dragged past the clip's ends; on release those past an end
  are let go and the ones still inside stay. The gain limits (silence, double) stay.

## Captions, decisions (user, 2026-12-07; not built)
- **CP1 Source.** Made automatically from a clip's speech, on this computer. (Typed scripts and
  .srt import were not chosen; they can come later.)
- **CP2 Look.** Default: a set number of characters per line (a setting) with the word being spoken
  highlighted. Options: one word at a time, a few lines at a time. Styles can be saved as presets.
- **CP3 Where they live.** One captions track at the top of the timeline, holding the captions of every
  clip, not a track per clip.
- **CP4 They follow their clip.** Move, trim or split the clip and its captions move, trim and split with
  it; delete the clip and its captions go too. Retime (change its speed) and the captions re-time so the
  words still land on the speech.
- **CP5 Editing words.** Tapping a caption opens, in the right panel, its words as boxes along a small
  timeline, each with a draggable start edge and an editable word; this is how a word's timing and text
  are fixed. Changing text keeps the word's slot in time.
- **CP6 Position.** Lower third, bottom centre inside a safe margin, right for vertical, landscape and
  square, and it follows the picture's shape smoothly when the aspect changes. Dragged on the preview to
  reposition (all captions, or one).
- **To settle before building:** what a split of a caption line does to its words; what happens to
  captions on a clip pulled out of the track and put elsewhere; the characters-per-line default;
  language support; how the highlight is drawn in the export (it must match the preview).

### Captions, settled 2026-12-07 (second round)
- **CP7 Defaults.** 18 characters per line. Languages: English and Mexican Spanish.
- **CP8 Words are the truth, lines are a view.** A caption stores its words, each with a start and end.
  The lines on screen are worked out from the words and the characters-per-line setting, so changing the
  setting or splitting a line re-wraps from the whole sentence and nothing is lost.
- **CP9 Split.** Splitting a caption clip cuts between words. Each half keeps its own words and the
  characters-per-line rule, and remembers the sentence it came from.
- **CP10 Move.** Captions follow their clip. A caption moved by hand stays where it was put and stops
  following (shown with a small pin) until unpinned. A clip pulled out and put elsewhere is just a move:
  its captions go with it.

### Captions, step 1 (patch 86, uncompiled)
- Captions made from speech are cut into lines of at most N characters (default 18, set in the Captions
  sheet with - and +, remembered; 8 to 60). A word longer than N has a line to itself.
- A stretch's time is shared among its lines by their length in characters, so the line timing is an
  estimate, not what the engine heard. Real per-word timing and the word editor come with step 3.
- Each caption stays up 0.4 s after its last word, or until the next one starts if that is sooner.
- Not yet: word highlight, one word at a time, the pin, captions following their clip, the word panel,
  the captions track at the top, Mexican Spanish check. Only the sheet's speech path is cut into lines;
  a typed script and SRT import keep their own lines.
- New strings are in English only, as the other recent patches' are; the locale test will ask for the
  rest.

### Captions, step 2 (patch 87, uncompiled)
- **Real word timing.** The speech engine now times each token (`set_token_timestamps`); a segment carries
  `words` (start, end, text), a word being a token that begins with a space plus the ones after it that do
  not. Held inside the segment; left empty when every word begins together (no timing), and for a line the
  loop-trimmer shortened. Captions use them when there, and estimate by word length when not.
- **Lines per caption** (1 to 3, default 1, remembered) beside characters per line. A caption holds up to
  that many lines of at most N characters; the words of a caption are spread so its lines are as near one
  length as they can be; lines are joined by a newline in the caption's text. A caption starts at its
  first word and ends at its last (plus the 0.4 s hold).
- The words are not yet stored on the caption (the highlight needs them there); that is the next step.
- **To do: Cmd+Shift+E** runs captions over the In-Out range (the I and O marks), or the whole timeline when
  there are none, for every clip with sound in it, in one go. Not built.

### Captions, step 3 (patch 88, uncompiled)
- **Words stored (CP8).** A caption made from speech carries one marker per word on its clip (name = the
  word, at = when it starts in the clip's own time, length = how long it was said). Typed scripts and
  SRT imports have none.
- **Highlight.** A caption with markers, no styled runs of its own, and as many markers as words is painted
  in phases: one still before the first word, then one per word with that word in yellow (the marker's
  colour when it has one) until the next word starts. The stills sit end to end, so on screen it is one
  caption. Only the first phase fades or moves in and only the last out; a Loop motion and a per-word
  reveal are not carried across phases yet. Preview and export share the painter, so they agree.
- **Cmd+Shift+E.** Captions every clip with sound that reaches into the In to Out range, or the whole
  timeline when no mark is set, one clip after another with the sheet's last settings (language, model,
  size, characters and lines). Captions outside the range are left out. Each clip is its own undo step.
  **Run it again to redo.** An Auto pass puts its captions on the caption lane already on the timeline (the
  highest one) and, first, takes off it every caption that touched the range (all of the lane when there
  is no range). So In/Out + Cmd+Shift+E again replaces what stood there, stray words and gaps with it,
  with no second lane. The first clip of a pass clears; later clips of the same pass only add. Change
  characters or lines in the sheet first to re-cut differently. The sheet's own button still adds a new lane.
  Not yet: choosing the highlight colour or style, one word at a time, the word panel.

### Captions, styling and templates (research 2026-12-07; decisions to confirm)
- Seen elsewhere: CapCut ships caption styles (glow, highlight, word, multiline) plus animations and per-word
  keyword highlight; DaVinci's Create Subtitles from Audio takes an In/Out range or the whole timeline and
  builds a plain subtitle track (styling is separate, via Text+ or presets); Premiere has caption styles and
  a track style but no native word-by-word highlight (a widely asked-for gap).
- Plan, in order: (1) highlight colour and style picker, (2) text styling for captions: colour, font, outline,
  soft shadow with blur, offset, colour and opacity (today shadow is on/off only), plate, (3) saved caption
  presets that carry look plus motion plus highlight, as a plain file, (4) import of ASS styles and karaoke
  timing and SRT/VTT, (5) look at Lottie for motion. CapCut, Premiere (.mogrt) and Final Cut (.moti)
  templates are closed formats for their own engines; they cannot be run here.

### Captions, preset files and soft shadow (patch 88, uncompiled)
- A title can now carry a **soft shadow** (`soft_shadow`: colour with its alpha, blur, distance, angle, as a
  shape's shadow does) and a **highlight colour** for a caption's spoken word (`highlight`). Both are saved
  in the project and are None for every title made before, which paint exactly as they did.
- **Preset files are the LynxCut preset format.** The existing text-preset TOML (a folder under text-presets/
  in the config directory, with its font beside it) takes new keys under `[style]`: `shadowColor`
  (`#rrggbbaa`), `shadowBlur`, `shadowDistance` (frame-height fractions), `shadowAngle` (degrees, 90 is
  down), `highlight` (`#rrggbb`). Any shadow key turns the soft shadow on. A caption look made from a preset
  keeps them. "Word pop" ships as the example (all caps, outline, soft shadow, yellow highlight).
- **Inspector (patch 90).** The Text tab, under Drop shadow while it is on: the shadow's colour (its alpha is
  its strength), blur, distance and angle; for a caption with timed words also "One word at a time" and
  "Spoken word" (the highlight colour). A caption's text styling goes to every caption on its lane. Turning
  Drop shadow off clears the shadow's own settings. The painter uses them only while Drop shadow is on.
- **One word at a time** (`one_word`, preset key `oneWord`): each word is shown alone, in the highlight
  colour, from when it starts to when the next starts; nothing shows before the first word.
- Not yet: saving a look back out as a preset, ASS import, Lottie, motion inside a preset.


## Ripple delete and trim mode (2026-12-08)

- **R1.** Ripple delete removes the clips, then closes each stretch they filled
  on every lane that is not locked, by the length of that stretch. A stretch
  something on those lanes still covers is not closed. Everything after it on
  the lanes moves together, so nothing falls out of step.
- **R2.** Trim mode (T): dragging a clip slips its footage; Option-drag slides
  the clip between neighbours; dragging where two clips touch rolls that cut;
  an edge with nothing against it trims. All by whole frames.
