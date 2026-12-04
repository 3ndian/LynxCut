# Timeline and editing rules

The single source of truth for how the editor behaves. When a behaviour
changes, edit its rule here in place (do not add a "later we changed it"
note): the file always describes how things work now, and the history is
in git. A rule marked **Proposed** is agreed in principle but not built.
Each rule has a stable ID so other documents and tests can point at it.

Status key: **Built** (in the app), **Proposed** (not built yet).

## Playhead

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

- **L1 (Proposed).** Three zones: a thin effects/titles band on top (one
  row by default), the video rows (three shown by default; empty ones are
  placeholders that become real rows when something is placed), and one
  small audio row at the bottom.
- **L2 (Proposed).** Draggable dividers between zones; their positions are
  saved with the project and remembered as the default for new timelines;
  named layout presets.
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

- **X1 (Proposed).** Every effect has Reset actions in its panel header:
  Reset values (back to defaults at the playhead, keyframes kept), Reset
  everything (values and all keyframes), and Delete keyframes (keeps the
  current look as a fixed value). Double-clicking a single slider resets
  only that control. One undo step each.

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
