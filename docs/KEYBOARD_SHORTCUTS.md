# Keyboard shortcuts

Shortcuts work when the editor window has focus. On macOS, `Ctrl` below means `⌘`.

These are the keys LynxCut ships with. Every one in the tables below except the window's own (see [Fixed keys](#fixed-keys)) can be changed in **Settings > Shortcuts**: click a row, press the new keys, or press `Escape` to cancel. A key another action already has moves to the new one, and the old action is left with no key until its row's Reset gives it back; **Reset all** puts every key back as shipped. The same page has a **Key set** choice (LynxCut, Premiere, Vegas, Razor Classic) that rebinds the table in one click; LynxCut's own keys already follow Resolve and Final Cut. Moving a single key afterwards leaves no set marked. The menus and the timeline's tooltips show the keys as they are now bound. The Shortcuts page is a desktop one; phones have no keyboard to bind.

Single-key shortcuts don't fire while typing in a text field.

On the start screen only `Ctrl` + `O`, `Ctrl` + `Q` (Windows/Linux) and `Ctrl` + `W` (macOS) work. `Escape` closes the sheet or dialog on top.

## Playback and navigation

| Shortcut | Action |
| --- | --- |
| `Space` | Play / pause (always at normal speed) |
| `L` | Play forward; press again for 2×, 4×, 8× |
| `J` | Play backward; press again for 2×, 4×, 8× |
| `K` | Stop |
| `Shift` + `L` | Play forward at half speed |
| `Shift` + `J` | Play backward at half speed |
| `Home` / `End` | Go to start / end of timeline |
| `↑` / `↓` | Go to the previous / next cut: the nearest clip start or end on any track |
| `←` / `→` | Step one frame back / forward, with that frame's sound (at least 40 ms of it) |
| `Shift` + `←` / `→` | Step ten frames back / forward (follows whatever key steps one) |

Pressing the other direction's key slows one step before it turns around. Up to 4× the pitch is kept; past that the picture scans and the sound rests. **Settings > General > Pitch follows speed** lets the pitch rise and fall with the speed instead, as on tape, at every speed.

## Editing

| Shortcut | Action |
| --- | --- |
| `Ctrl` + `B` | Split the selected clips at the playhead (every clip under it when nothing is selected) |
| `B` | Toggle the split (razor) tool |
| `Q` | Delete left: cut the clip from its start up to the playhead |
| `W` | Delete right: cut the clip from the playhead to its end |
| `F` | Freeze frame at the playhead |
| `I` / `O` | Mark In / Mark Out at the playhead: the part of the timeline an export takes |
| `Alt` + `X` | Clear both marks |
| `Delete` / `Backspace` | Delete selection |
| `Shift` + `Delete` / `Backspace` | Ripple delete (close the gap) |
| `Ctrl` + `Z` | Undo |
| `Ctrl` + `Shift` + `Z`, or `Ctrl` + `Y` on Windows/Linux | Redo |
| `Ctrl` + `A` | Select all |
| `Ctrl` + `C` / `Ctrl` + `V` | Copy / paste |
| `Ctrl` + `D` | Duplicate the selected clip |
| `H` | Toggle the pan (hand) tool |
| `N` | Toggle snapping |
| `M` | Mute / unmute the selected clip |
| `Shift` + `D` | Show the picture without its effects (the monitor only; export is unchanged) |
| `Ctrl` + `Alt` + `L` / `Ctrl` + `Alt` + `Shift` + `L` | Link the selected clips so they move, trim and cut together / unlink them |
| `Ctrl` + `Shift` + `L` | Linked selection on / off: off, clicking a clip picks it alone and links wait |
| `Shift` + `F` | Reveal the selected clip's file in the media bin |
| `Ctrl` + `Alt` + `V` | Paste attributes: the copied clip's look and sound onto the selected clips (the clip's menu has effects only, picture only, sound only) |
| `Alt` + `,` / `Alt` + `.` | Slip the selected clips one frame back / forward (add `Shift` for ten) |
| `Alt` + `[` / `Alt` + `]` | Slide the selected clip one frame back / forward between its neighbours |
| `Ctrl` + `Alt` + `,` / `Ctrl` + `Alt` + `.` | Roll the cut at the end of the selected clip one frame back / forward |
| `Shift` + `M` | Add a marker at the playhead |
| `Alt` + `Shift` + `M` | Remove the marker nearest the playhead |
| `Alt` + `↑` / `Alt` + `↓` | Go to the previous / next marker |
| `Ctrl` + `Alt` + `D` | Duck the selected sound under every other clip with sound |
| `Ctrl` + `Alt` + `G` | Make the selected clips one compound clip |
| `Ctrl` + `Alt` + `Shift` + `G` | Break a compound clip apart |
| `S` | Toggle preview axis overlay |

The Export sheet has an **Only part of the timeline** switch with **Start** and **End** times under it. They open on the In and Out marks when any are set (and the switch is on), otherwise on the whole timeline, and either can be typed over (`1:15`, `1:15.5` or `75`): the file is the part between them, exactly as it plays there. The marks show on the ruler as flags with the part shaded, are not saved with the project, and go when it is closed. Dragging a rectangle over empty timeline selects each clip as the rectangle touches it, and lets it go again if the rectangle moves back.

`Q` and `W` cut the selected clips the playhead is over, as one undo step; with nothing selected they cut the one clip under the playhead, and ask you to select one when there are several. On a magnetic timeline the gap closes up, and after `Q` the playhead lands on the frame it was showing. Both are also in a clip's right-click menu, which is the **More** menu on a phone.

## Project and app

| Shortcut | Action |
| --- | --- |
| `Ctrl` + `S` | Save project |
| `Ctrl` + `E` | Export |
| `Ctrl` + `I` | Import media |
| `Ctrl` + `,` | Settings |
| `Ctrl` + `=` / `Ctrl` + `+` | Zoom timeline in |
| `Ctrl` + `-` | Zoom timeline out |

## Fixed keys

These belong to the window and can't be rebound; Settings > Shortcuts refuses them.

| Shortcut | Action |
| --- | --- |
| `Ctrl` + `O` | Open project |
| `Ctrl` + `W` | Close project (close window on macOS) |
| `Ctrl` + `Q` | Quit (Windows/Linux) |
| `F10`, `Alt` + `F` / `E` / `V` | Open app menus (Windows/Linux) |
| `Escape` | Close the sheet on top; cancel a rebind in Settings > Shortcuts |

## Preview handles

Click a picture on the preview to see its handles.

| Drag | Does |
|---|---|
| Corner | Scales the whole picture about its centre |
| Side | Scales the whole picture about its centre, driven by that side |
| `Option` + side | Pulls only that axis (squash / stretch) |
| `Shift` + side | Crops that edge |
| `Shift` + corner | Crops the two edges that meet at the corner |
| `Shift` + `Option` + side | Skews: that edge slides along itself, the far edge stays put |
| `Shift` + `Option` + corner | Skews both ways: the corner follows the pointer, the opposite corner stays put |

Titles and shapes keep their own side handles (wrap width, box size).

## Where a dragged clip lands

`Shift+T` switches between two ways a clip behaves when you drop it onto
others on the same lane:

| Mode | Does |
|---|---|
| Overwrite (default) | The clip covers what is under it: that is trimmed, cut in two, or removed |
| Push | The clip shoves the neighbours ahead of it, so nothing is cut or lost. Clips before it pack against the start of the timeline at the tightest |

## Trim tools on their own keys

As in Resolve and Premiere, pick a tool with a key, then drag. Press the
same key again, or `A`, to go back to the select tool.

| Key | Tool | Drag |
|---|---|---|
| `A` | Select | Moves clips, trims an edge, rolls on a seam's strip |
| `Y` | Slip | A clip: slips its footage under it |
| `U` | Slide | A clip: slides it between its neighbours |
| `R` | Roll | A cut where two clips touch (either side of it) |
| `E` | Ripple | A clip's edge: the lane closes behind it |

`T` still gives the dynamic trim mode below, where the pointer's place on
the clip picks the edit. A trim tool and trim mode are never on together.

## Seams and cursors

Where two clips touch, the outer half of each clip's edge grab (the strip
nearest the cut) rolls the cut, in trim mode or out of it. The inner half
trims that clip alone (and ripples in trim mode). The cursor tells you
before you press: a two-way bar on the cut, a one-way arrow on the left or
right edge of a clip, a move cursor on a clip's body in trim mode, a hand
otherwise.

## Trim mode

`T` turns trim mode on and off. While it is on:

| Drag | Does |
|---|---|
| A clip | Slips the footage under it (the clip stays, the picture moves) |
| `Option` + a clip | Slides it between its neighbours |
| An edge | Ripples: the clip's edge moves and the lane closes behind it |
| The strip of an edge right on a cut where two clips touch | Rolls the cut |

Drags move by whole frames. `Shift`+`Delete` ripples: the gap closes on every
lane that is not locked, so music, titles and captions stay in step. A stretch
that something on another lane still covers stays open.

In the Effects list, drag a card's header up or down to change its place in
the order; the other cards fold while you drag.
