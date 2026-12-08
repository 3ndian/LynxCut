// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! What was said in a clip, as captions: the one way words heard become
//! captions, for every caller - the desktop's Captions sheet, the phone app
//! and an agent through the API - so captions look and time the same
//! whoever asked for them.
//!
//! Captions go on a caption lane, laid by one `PlaceCaptions`: one edit
//! however many there are, and one look the lane keeps, so restyling them
//! all is one `SetCaptionLook` rather than an edit to every caption.

use concat_doc::commands::{Command, Cue};
use concat_doc::model::{CaptionLook, Title};
use concat_doc::{Tick, TickLen};

/// Where a caption sits, by the sheet's row: a frame-height fraction from
/// the centre, positive down. Bottom, centre, top.
pub const CAPTION_OFFSETS: [f64; 3] = [0.35, 0.0, -0.35];

/// A caption's cap height by the sheet's row, as a fraction of the frame:
/// small, medium, large.
pub const CAPTION_SIZES: [f64; 3] = [0.04, 0.05, 0.065];

/// The shortest a caption stays up, in seconds: a word on its own is not a
/// flicker.
const SHORTEST: f64 = 0.2;

/// One stretch of speech: when it starts and ends in the clip's own
/// source, in seconds, and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    /// Seconds into the clip's sound.
    pub start: f64,
    /// Seconds into the clip's sound.
    pub end: f64,
    /// What was said.
    pub text: String,
}

/// The cues for what was heard in a clip that starts at `clip_start` on
/// the timeline and plays at `speed`: one a stretch, where it was said and
/// never shorter than a word can be read. Stretches with no words are left
/// out.
pub fn heard_cues(heard: &[Heard], clip_start: f64, speed: f64) -> Vec<Cue> {
    let speed = if speed > 0.0 { speed } else { 1.0 };
    heard
        .iter()
        .filter(|stretch| !stretch.text.trim().is_empty())
        .filter_map(|stretch| {
            let start = Tick::from_display_seconds((clip_start + stretch.start / speed).max(0.0))?;
            let seconds = ((stretch.end - stretch.start) / speed).max(SHORTEST);
            let len = TickLen::try_from(Tick::from_display_seconds(seconds)?.get()).ok()?;
            Some(Cue {
                start,
                len,
                words: stretch.text.trim().to_owned(),
                timing: Vec::new(),
            })
        })
        .collect()
}

/// How many characters a caption line holds unless the person says.
pub const CHARS_PER_LINE: u32 = 18;

/// How long a caption stays up after its last word, in seconds, when
/// nothing follows it sooner.
pub const HOLD: f64 = 0.4;

/// One caption cut from a stretch: when it starts and ends, its words
/// (lines joined by a newline) and each word with its own start and end,
/// all in the stretch's own seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    /// When its first word starts.
    pub start: f64,
    /// When its last word ends.
    pub end: f64,
    /// What it says, its lines joined by a newline.
    pub text: String,
    /// Each word, with when it starts and ends.
    pub words: Vec<(f64, f64, String)>,
}

/// A stretch's words with times guessed from their length: the stretch's
/// time shared out in step with the characters, spaces included, so a long
/// word takes longer than a short one. For when the engine gave no timing
/// of its own for them.
pub fn estimate_words(start: f64, end: f64, text: &str) -> Vec<(f64, f64, String)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let total: f64 = words
        .iter()
        .map(|word| (word.chars().count() + 1) as f64)
        .sum();
    let span = (end - start).max(0.0);
    let mut at = start;
    words
        .into_iter()
        .map(|word| {
            let share = span * (word.chars().count() + 1) as f64 / total;
            let timed = (at, at + share, word.to_owned());
            at += share;
            timed
        })
        .collect()
}

/// Timed words laid into captions of up to `lines` lines, each line of at
/// most `chars` characters (a word longer than that has a line to itself).
/// The words fill lines greedily and `lines` lines make a caption; the
/// words of a caption are then spread so its lines are as near one length
/// as they can be. A caption starts with its first word and ends with its
/// last, and its lines are joined with a newline. `chars` of zero is one
/// caption of everything.
pub fn cut_into_lines(words: &[(f64, f64, String)], chars: usize, lines: usize) -> Vec<Caption> {
    if words.is_empty() {
        return Vec::new();
    }
    if chars == 0 {
        let text = words.iter().map(|word| word.2.as_str()).collect::<Vec<_>>();
        return vec![Caption {
            start: words[0].0,
            end: words[words.len() - 1].1,
            text: text.join(" "),
            words: words.to_vec(),
        }];
    }
    let lines = lines.max(1);
    // Greedy lines, as ranges of the words.
    let mut greedy: Vec<std::ops::Range<usize>> = Vec::new();
    let (mut first, mut length) = (0, 0);
    for (place, word) in words.iter().enumerate() {
        let size = word.2.chars().count();
        let joined = if place == first {
            size
        } else {
            length + 1 + size
        };
        if place > first && joined > chars {
            greedy.push(first..place);
            first = place;
            length = size;
        } else {
            length = joined;
        }
    }
    greedy.push(first..words.len());
    greedy
        .chunks(lines)
        .map(|group| {
            let range = group[0].start..group[group.len() - 1].end;
            let pieces = balanced(&words[range.clone()], group.len());
            let text = pieces
                .iter()
                .map(|piece| {
                    piece
                        .iter()
                        .map(|word| word.2.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect::<Vec<_>>()
                .join("\n");
            Caption {
                start: words[range.start].0,
                end: words[range.end - 1].1,
                text,
                words: words[range].to_vec(),
            }
        })
        .collect()
}

/// `words` in `lines` runs, in order, so that the longest run is as short
/// as it can be; among those, the earlier ones are fuller.
fn balanced(words: &[(f64, f64, String)], lines: usize) -> Vec<&[(f64, f64, String)]> {
    let lines = lines.clamp(1, words.len().max(1));
    if lines == 1 {
        return vec![words];
    }
    let size = |from: usize, to: usize| -> usize {
        words[from..to]
            .iter()
            .map(|word| word.2.chars().count())
            .sum::<usize>()
            + (to - from).saturating_sub(1)
    };
    // best[k][i]: the least longest-run for the first i words in k runs.
    let n = words.len();
    let mut best = vec![vec![usize::MAX; n + 1]; lines + 1];
    let mut cut = vec![vec![0usize; n + 1]; lines + 1];
    best[0][0] = 0;
    for k in 1..=lines {
        for i in k..=n {
            for j in (k - 1)..i {
                if best[k - 1][j] == usize::MAX {
                    continue;
                }
                let longest = best[k - 1][j].max(size(j, i));
                if longest < best[k][i] {
                    best[k][i] = longest;
                    cut[k][i] = j;
                }
            }
        }
    }
    let mut ends = Vec::new();
    let (mut k, mut i) = (lines, n);
    while k > 0 {
        ends.push(i);
        i = cut[k][i];
        k -= 1;
    }
    ends.reverse();
    let mut from = 0;
    ends.into_iter()
        .map(|to| {
            let run = &words[from..to];
            from = to;
            run
        })
        .collect()
}

/// A caption lane's look: the kept look where there is one (family,
/// weight, colours, stroke, shadow, background) at the sheet's size and
/// place, the bundled face otherwise. `look` is (offset from the middle,
/// size).
pub fn caption_look(look: (f64, f64), base: Option<&Title>) -> CaptionLook {
    let (offset_y, font_size) = look;
    let title = match base {
        Some(base) => Title {
            content: String::new(),
            font_size,
            max_width: 0.0,
            max_height: 0.0,
            // Runs are some words' looks, and these are other words.
            runs: Vec::new(),
            ..base.clone()
        },
        None => Title {
            content: String::new(),
            font_family: "Hanken Grotesk".to_owned(),
            font_size,
            font_weight: 600.0,
            ..Title::default()
        },
    };
    CaptionLook { title, offset_y }
}

/// `cues` laid on a new caption lane in `look` over `base`, as one edit.
/// None when no cue has words.
pub fn place_captions(cues: Vec<Cue>, look: (f64, f64), base: Option<&Title>) -> Option<Command> {
    let cues: Vec<Cue> = cues
        .into_iter()
        .filter(|cue| !cue.words.trim().is_empty())
        .collect();
    (!cues.is_empty()).then(|| Command::PlaceCaptions {
        lane: None,
        look: caption_look(look, base),
        cues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_doc::Doc;
    use concat_doc::model::{Color, Content, LaneId};

    fn heard(start: f64, end: f64, text: &str) -> Heard {
        Heard {
            start,
            end,
            text: text.to_owned(),
        }
    }

    fn secs(len: TickLen) -> f64 {
        concat_doc::TickDur::from(len).display_seconds()
    }

    #[test]
    fn a_stretch_lands_where_it_was_said_at_the_clips_speed() {
        let cues = heard_cues(
            &[heard(2.0, 4.0, " hello "), heard(5.0, 5.05, "hi")],
            10.0,
            2.0,
        );
        assert_eq!(cues[0].start.display_seconds(), 11.0);
        assert_eq!(secs(cues[0].len), 1.0);
        assert_eq!(cues[0].words, "hello");
        assert_eq!(cues[1].start.display_seconds(), 12.5);
        assert_eq!(secs(cues[1].len), SHORTEST, "long enough to read");
    }

    fn said(start: f64, end: f64, text: &str) -> Vec<(f64, f64, String)> {
        estimate_words(start, end, text)
    }

    #[test]
    fn a_stretch_is_cut_into_lines_of_about_eighteen_characters() {
        let lines = cut_into_lines(
            &said(0.0, 6.0, "the quick brown fox jumps over the lazy dog"),
            18,
            1,
        );
        assert!(lines.iter().all(|line| line.text.chars().count() <= 18));
        assert_eq!(
            lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            "the quick brown fox jumps over the lazy dog"
        );
        assert_eq!(lines.first().unwrap().start, 0.0);
        assert!((lines.last().unwrap().end - 6.0).abs() < 1e-9);
        for pair in lines.windows(2) {
            assert!((pair[0].end - pair[1].start).abs() < 1e-9);
        }
    }

    #[test]
    fn a_long_word_has_a_line_to_itself_and_zero_is_no_cutting() {
        let lines = cut_into_lines(&said(0.0, 2.0, "a internationalisation b"), 10, 1);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].text, "internationalisation");
        assert_eq!(cut_into_lines(&said(0.0, 2.0, "a b c"), 0, 1).len(), 1);
        assert!(cut_into_lines(&said(0.0, 2.0, "   "), 18, 1).is_empty());
    }

    #[test]
    fn two_lines_to_a_caption_are_made_as_even_as_they_can_be() {
        let text = "one two three four five six";
        let captions = cut_into_lines(&said(0.0, 6.0, text), 20, 2);
        assert_eq!(captions.len(), 1);
        let lines: Vec<&str> = captions[0].text.split('\n').collect();
        assert_eq!(lines.len(), 2);
        let (a, b) = (lines[0].chars().count(), lines[1].chars().count());
        assert!(a.abs_diff(b) <= 4, "{lines:?}");
        // Real word times give a caption its first word's start and its last word's end.
        let timed = vec![(1.0, 1.2, "hi".to_owned()), (1.3, 1.6, "there".to_owned())];
        let one = cut_into_lines(&timed, 18, 1);
        assert_eq!((one[0].start, one[0].end), (1.0, 1.6));
        assert_eq!(one[0].words.len(), 2);
    }

    #[test]
    fn a_stretch_with_no_words_is_left_out() {
        assert!(heard_cues(&[heard(0.0, 1.0, "   ")], 0.0, 1.0).is_empty());
        assert!(place_captions(Vec::new(), (0.0, 0.05), None).is_none());
    }

    /// Placed captions are one edit on one new caption lane, each a title
    /// in the lane's look with its own words; one change to the look
    /// restyles them all and keeps their words.
    #[test]
    fn captions_are_one_lane_one_edit_and_one_look() {
        let mut doc = Doc::new();
        let lanes = doc.model().lanes.len();
        let cues = heard_cues(
            &[
                heard(0.0, 1.5, "one"),
                heard(1.0, 3.0, "two"),
                heard(4.0, 5.0, "three"),
            ],
            0.0,
            1.0,
        );
        let command = place_captions(cues, (CAPTION_OFFSETS[0], CAPTION_SIZES[1]), None)
            .expect("words to place");
        let lane: LaneId = doc
            .apply(command)
            .created
            .expect("the lane")
            .typed()
            .expect("a lane");
        assert_eq!(doc.model().lanes.len(), lanes + 1, "one new lane");
        let on = |doc: &Doc| -> Vec<(String, Color, f64)> {
            doc.model()
                .items
                .index()
                .on_lane(lane)
                .filter_map(|(id, _, _)| doc.model().items.get(id).cloned())
                .map(|item| match &item.content {
                    Content::Title(title) => (
                        title.content.clone(),
                        title.color,
                        item.picture.offset_y.value,
                    ),
                    _ => panic!("a title"),
                })
                .collect()
        };
        let captions = on(&doc);
        assert_eq!(captions.len(), 3);
        assert!(captions.iter().all(|c| c.2 == CAPTION_OFFSETS[0]));
        let mut look = doc
            .model()
            .lanes
            .get(lane)
            .and_then(|lane| lane.captions.clone())
            .expect("a caption lane");
        let gold = Color::rgb(0xff, 0xd6, 0x0a);
        look.title.color = gold;
        look.offset_y = -0.3;
        doc.apply(Command::SetCaptionLook {
            lane,
            look: Some(look),
        });
        assert_eq!(
            on(&doc),
            vec![
                ("one".to_owned(), gold, -0.3),
                ("two".to_owned(), gold, -0.3),
                ("three".to_owned(), gold, -0.3),
            ]
        );
    }
}
