//! Turns the exact times of a song into written music: bars, note values, rests and ties.
//!
//! All times are whole ticks, so sixteenths, thirty-seconds and triplets are exact.

use crate::music::{self, Spelled};
use crate::reading::Clef;
use crate::rhythm::Meter;
use crate::song::{Hand, Song, CHORD_EPSILON};
use crate::timeline;
use anyhow::{bail, Result};
use std::collections::{BTreeMap, HashMap};

pub const QUARTER: u32 = 24;
const EIGHTH: u32 = QUARTER / 2;
/// Longer pieces are almost certainly broken files.
const MAX_BARS: usize = 3000;

#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub pitch: u8,
    pub spelled: Spelled,
    pub finger: Option<u8>,
}

/// A chord, or a rest if it has no heads.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Ticks from the start of the bar.
    pub start: u32,
    pub len: u32,
    /// Sorted from low to high.
    pub heads: Vec<Head>,
    /// Continues the same notes of the event before.
    pub tied_from: bool,
    pub tied_to: bool,
}

impl Event {
    pub fn is_triplet(&self) -> bool {
        !self.len.is_multiple_of(3)
    }

    /// Number of flags or beams.
    pub fn flags(&self) -> u32 {
        match self.len {
            0..=4 => 3,
            5..=7 | 9 => 2,
            8..=12 | 18 => 1,
            _ => 0,
        }
    }

    pub fn is_dotted(&self) -> bool {
        [144, 72, 36, 18, 9].contains(&self.len)
    }
}

/// Upper and lower voice. The lower one is often empty.
pub type Voices = [Vec<Event>; 2];

pub struct Bar {
    pub number: u32,
    pub grid: Grid,
    /// Set if a new meter begins here, always in the first bar.
    pub new_meter: Option<Meter>,
    /// Quarter notes per minute if the tempo is clearly different from here on.
    pub new_bpm: Option<f64>,
    /// One entry per staff.
    pub staves: Vec<Voices>,
}

pub struct Score {
    pub clefs: Vec<Clef>,
    pub bars: Vec<Bar>,
    /// Tempo of the first bar in quarter notes per minute.
    pub bpm: f64,
}

/// Length and beats of a bar in ticks.
#[derive(Clone, Debug)]
pub struct Grid {
    pub bar: u32,
    /// Start and length of each beat.
    pub beats: Vec<(u32, u32)>,
    allows_triplets: bool,
}

impl Grid {
    fn new(meter: Meter, bar: u32) -> Self {
        let groups: Vec<u32> = meter.groups.into_iter().filter(|g| *g > 0).collect();
        // Eighth meters are counted in their accent groups, others in quarters.
        let in_groups = meter.pulse_len == 0.5 && groups.iter().all(|g| *g <= 3);
        let lengths = if in_groups {
            groups.iter().map(|g| g * EIGHTH).collect()
        } else {
            vec![QUARTER; bar.div_ceil(QUARTER) as usize]
        };
        let mut beats = Vec::new();
        let mut start = 0;
        for length in lengths {
            if start < bar {
                beats.push((start, length.min(bar - start)));
            }
            start += length;
        }
        Self {
            bar,
            beats,
            allows_triplets: meter.pulse_len >= 1.0,
        }
    }

    /// Start and length of the beat at a tick of the bar.
    fn beat_at(&self, tick: u32) -> (u32, u32) {
        let beat = self.beats.iter().rev().find(|b| b.0 <= tick);
        beat.copied().unwrap_or((0, self.bar))
    }

    fn is_beat(&self, offset: u32) -> bool {
        offset == self.bar || self.beats.iter().any(|b| b.0 == offset)
    }

    /// Splits a length inside a bar into note values that keep the beats visible.
    fn split(&self, start: u32, end: u32, is_rest: bool) -> Vec<(u32, u32)> {
        const WHOLE_BEATS: [u32; 6] = [144, 96, 72, 48, 36, 24];
        const WITHIN_BEAT: [u32; 9] = [36, 24, 18, 12, 9, 6, 3, 16, 8];
        let mut parts = Vec::new();
        let mut at = start;
        while at < end {
            let (beat, beat_len) = self.beat_at(at);
            let left = end - at;
            let on_beat = at == beat;
            let syncopated = !is_rest
                && beat_len == QUARTER
                && at - beat == EIGHTH
                && left == QUARTER
                && !(self.bar == 4 * QUARTER && at < 2 * QUARTER && end > 2 * QUARTER);
            let whole = WHOLE_BEATS.into_iter().find(|v| {
                let plain = !is_rest || [96, 48, 24].contains(v);
                // Half rests only start on the first or third beat.
                let placed = !is_rest || *v == QUARTER || at.is_multiple_of(*v);
                on_beat && *v <= left && plain && placed && self.is_beat(at + v)
            });
            let dotted = !is_rest && on_beat && beat_len == QUARTER && left == 36;
            let value = if syncopated {
                QUARTER
            } else if dotted {
                36
            } else if let Some(value) = whole {
                value
            } else {
                let room = left.min(beat + beat_len - at);
                let fits = |v: &u32| {
                    let same_kind = v.is_multiple_of(3) == room.is_multiple_of(3);
                    let plain =
                        !is_rest || (![36, 18, 9].contains(v) && (at - beat).is_multiple_of(*v));
                    *v <= room && same_kind && plain
                };
                WITHIN_BEAT.into_iter().find(fits).unwrap_or(room)
            };
            parts.push((at, value));
            at += value;
        }
        parts
    }
}

/// All bars of a song with their start in ticks.
struct Bars {
    list: Vec<(u32, Grid, timeline::Bar)>,
}

impl Bars {
    fn new(song: &Song) -> Result<Self> {
        let ticks = |beat: f64| (beat * f64::from(QUARTER)).round() as u32;
        let mut list = Vec::new();
        // Notes that end late may reach into one more bar.
        for bar in song.timeline.bars(0.0, song.end() + 1.0) {
            if list.len() == MAX_BARS {
                bail!("Das Stück ist für ein Notenblatt zu lang.");
            }
            let (start, end) = (ticks(bar.start), ticks(bar.end));
            if end > start {
                list.push((start, Grid::new(bar.meter, end - start), bar));
            }
        }
        Ok(Self { list })
    }

    /// Index, start and grid of the bar at a tick.
    fn at(&self, tick: u32) -> (usize, u32, &Grid) {
        let after = self.list.partition_point(|b| b.0 <= tick);
        let index = after.saturating_sub(1);
        (index, self.list[index].0, &self.list[index].1)
    }

    /// Start and length of the beat at a tick counted from the start of the song.
    fn beat_at(&self, tick: u32) -> (u32, u32) {
        let (_, start, grid) = self.at(tick);
        let (beat, len) = grid.beat_at(tick - start);
        (start + beat, len)
    }
}

/// Average tempo of a bar in quarter notes per minute.
fn bar_bpm(song: &Song, bar: &timeline::Bar) -> f64 {
    let seconds = song.timeline.seconds(bar.end) - song.timeline.seconds(bar.start);
    (bar.end - bar.start) * 60.0 / seconds
}

/// A note with written start and end, counted from the start of the song.
#[derive(Clone, Debug)]
struct Written {
    start: u32,
    end: u32,
    head: Head,
}

impl Score {
    pub fn new(song: &Song) -> Result<Self> {
        const CLEAR_CHANGE: f64 = 0.12;
        const STEADY: f64 = 0.04;
        let hands: Vec<Hand> = [Hand::Right, Hand::Left]
            .into_iter()
            .filter(|h| song.has_hand(*h))
            .collect();
        if hands.is_empty() {
            bail!("Das Stück enthält keine Noten.");
        }
        let grids = Bars::new(song)?;
        let mut clefs = Vec::new();
        let mut staves = Vec::new();
        for hand in hands {
            let notes = write_notes(song, hand, &grids);
            clefs.push(clef_for(hand, &notes));
            staves.push(separate_voices(notes).map(|voice| write_voice(&voice, &grids)));
        }
        let used = || staves.iter().flatten().flat_map(BTreeMap::keys);
        let first = used().min().copied().unwrap_or(0);
        let last = used().max().copied().unwrap_or(0);
        let mut shown_meter = None;
        let bpm = bar_bpm(song, &grids.list[first].2);
        let mut shown_bpm = bpm;
        let mut bars = Vec::new();
        for index in first..=last {
            let (_, grid, bar) = &grids.list[index];
            let new_meter = Some(bar.meter).filter(|m| shown_meter != Some(*m));
            shown_meter = Some(bar.meter);
            // Small variations of a played tempo are not worth a mark.
            let this_bpm = bar_bpm(song, bar);
            let next_bpm = grids
                .list
                .get(index + 1)
                .map_or(this_bpm, |b| bar_bpm(song, &b.2));
            let differs = (this_bpm / shown_bpm - 1.0).abs() > CLEAR_CHANGE;
            let is_steady = (next_bpm / this_bpm - 1.0).abs() < STEADY;
            let new_bpm = (differs && is_steady).then_some(this_bpm);
            shown_bpm = new_bpm.unwrap_or(shown_bpm);
            let staves = staves
                .iter_mut()
                .map(|voices| {
                    let [upper, lower] = voices;
                    let mut bar = [upper, lower].map(|v| v.remove(&index).unwrap_or_default());
                    // Rests of the lower voice are left out unless it plays alone.
                    let counted = usize::from(bar[0].is_empty() && !bar[1].is_empty());
                    fill_rests(&mut bar[counted], grid);
                    bar
                })
                .collect();
            bars.push(Bar {
                number: bar.index + 1,
                grid: grid.clone(),
                new_meter,
                new_bpm,
                staves,
            });
        }
        Ok(Self { clefs, bars, bpm })
    }
}

/// Parts that lie unusually low or high get the clef that fits them.
fn clef_for(hand: Hand, notes: &[Written]) -> Clef {
    let sum: u32 = notes.iter().map(|n| u32::from(n.head.pitch)).sum();
    let mean = f64::from(sum) / notes.len().max(1) as f64;
    let limit = if hand == Hand::Right { 54.0 } else { 65.0 };
    if mean > limit {
        Clef::Treble
    } else {
        Clef::Bass
    }
}

/// Moves the notes of one hand to the grid that fits each beat best.
fn write_notes(song: &Song, hand: Hand, grid: &Bars) -> Vec<Written> {
    let ticks = |beats: f64| (beats * f64::from(QUARTER)).max(0.0);
    let notes = || song.notes.iter().filter(move |n| n.hand == hand);
    let mut onsets: BTreeMap<(u32, u32), Vec<f64>> = BTreeMap::new();
    for note in notes() {
        let at = ticks(note.start);
        // The small tolerance keeps rounded times on their beat.
        let beat = grid.beat_at((at + 0.01) as u32);
        let offset = (at - f64::from(beat.0)).max(0.0);
        onsets.entry(beat).or_default().push(offset);
    }
    let steps: HashMap<u32, u32> = onsets
        .into_iter()
        .map(|(beat, mut offsets)| {
            offsets.sort_by(f64::total_cmp);
            let triplets = grid.at(beat.0).2.allows_triplets && beat.1 == QUARTER;
            (beat.0, best_step(&offsets, triplets))
        })
        .collect();
    let snap = |at: f64| -> (u32, u32) {
        let (beat, len) = grid.beat_at((at + 0.01) as u32);
        let step = steps.get(&beat).copied().unwrap_or(EIGHTH);
        let offset = ((at - f64::from(beat)) / f64::from(step)).round().max(0.0) as u32 * step;
        (beat + offset.min(len), step)
    };
    let mut written: Vec<Written> = notes()
        .map(|note| {
            let (start, step) = snap(ticks(note.start));
            let (end, _) = snap(ticks(note.start + note.duration));
            Written {
                start,
                end: end.max(start + step),
                head: Head {
                    pitch: note.pitch,
                    spelled: music::spell(note.pitch, song.spelling),
                    finger: note.finger,
                },
            }
        })
        .collect();
    written.sort_by_key(|n| (n.start, n.head.pitch, std::cmp::Reverse(n.end)));
    written.dedup_by_key(|n| (n.start, n.head.pitch));
    written
}

/// Chooses the step that matches the sorted note starts of a beat. Simple rhythms win
/// if several fit, because played recordings are never exact.
fn best_step(offsets: &[f64], allow_triplets: bool) -> u32 {
    const STEPS: [(u32, f64); 4] = [(EIGHTH, 0.0), (6, 0.01), (8, 0.015), (3, 0.04)];
    const MERGED_NOTES: f64 = 0.1;
    let cost = |step: u32, effort: f64| {
        let slot = |offset: f64| (offset / f64::from(step)).round();
        let error: f64 = offsets
            .iter()
            .map(|o| (o - slot(*o) * f64::from(step)).abs() / f64::from(QUARTER))
            .sum();
        let merged = offsets.windows(2).filter(|pair| {
            let apart = (pair[1] - pair[0]) / f64::from(QUARTER) > CHORD_EPSILON;
            apart && slot(pair[0]) == slot(pair[1])
        });
        effort + error / offsets.len().max(1) as f64 + MERGED_NOTES * merged.count() as f64
    };
    STEPS
        .into_iter()
        .filter(|(step, _)| allow_triplets || *step != 8)
        .min_by(|a, b| cost(a.0, a.1).total_cmp(&cost(b.0, b.1)))
        .map_or(EIGHTH, |(step, _)| step)
}

/// Puts notes that are held while others move into a voice of their own.
fn separate_voices(notes: Vec<Written>) -> [Vec<Written>; 2] {
    let mut lower: Vec<Option<bool>> = vec![None; notes.len()];
    for (index, held) in notes.iter().enumerate() {
        let later = notes.partition_point(|n| n.start <= held.start);
        let Some(next) = notes.get(later) else {
            break;
        };
        if held.end < next.start + EIGHTH {
            continue;
        }
        let until = notes.partition_point(|n| n.start < held.end);
        let moving = &notes[later..until];
        let sum: u32 = moving.iter().map(|n| u32::from(n.head.pitch)).sum();
        let is_lower = u32::from(held.head.pitch) * (moving.len() as u32) < sum;
        let is_lower = *lower[index].get_or_insert(is_lower);
        let chord = notes.partition_point(|n| n.start < held.start);
        for other in (chord..until).filter(|o| *o != index) {
            let note = &notes[other];
            // Chord notes that are held as well stay together with this one.
            let together = note.start == held.start && note.end >= next.start + EIGHTH;
            lower[other].get_or_insert(if together { is_lower } else { !is_lower });
        }
    }
    let mut voices = [Vec::new(), Vec::new()];
    for (note, lower) in notes.into_iter().zip(lower) {
        voices[usize::from(lower.unwrap_or(false))].push(note);
    }
    voices
}

/// Writes one voice as chords, split at bar lines and beats. Rests are not included.
fn write_voice(notes: &[Written], grids: &Bars) -> BTreeMap<usize, Vec<Event>> {
    let mut bars: BTreeMap<usize, Vec<Event>> = BTreeMap::new();
    let chords: Vec<&[Written]> = notes.chunk_by(|a, b| a.start == b.start).collect();
    for (index, chord) in chords.iter().enumerate() {
        let start = chord[0].start;
        let next = chords.get(index + 1).map_or(u32::MAX, |c| c[0].start);
        let played = chord.iter().map(|n| n.end).max().unwrap_or(start);
        let end = written_end(start, played.min(next), next, grids);
        let heads: Vec<Head> = chord.iter().map(|n| n.head.clone()).collect();

        let mut from = start;
        while from < end {
            let (bar, origin, grid) = grids.at(from);
            let until = end.min(origin + grid.bar);
            if until <= from {
                // The last bar is always long enough, this only guards the loop.
                break;
            }
            for (at, len) in grid.split(from - origin, until - origin, false) {
                bars.entry(bar).or_default().push(Event {
                    start: at,
                    len,
                    heads: heads.clone(),
                    tied_from: origin + at > start,
                    tied_to: origin + at + len < end,
                });
            }
            from = until;
        }
    }
    bars
}

/// Closes the small gaps between played notes, which are no written rests.
fn written_end(start: u32, end: u32, next: u32, grids: &Bars) -> u32 {
    let (_, origin, grid) = grids.at(end.saturating_sub(1));
    let limit = next.min((origin + grid.bar).max(end));
    let gap = limit - end;
    let nearly_full = (end - start) * 5 >= (limit - start) * 4;
    if gap < 8 || (nearly_full && gap < QUARTER) {
        limit
    } else {
        end
    }
}

fn fill_rests(events: &mut Vec<Event>, grid: &Grid) {
    let rest = |(start, len)| Event {
        start,
        len,
        heads: Vec::new(),
        tied_from: false,
        tied_to: false,
    };
    if events.is_empty() {
        events.push(rest((0, grid.bar)));
        return;
    }
    let mut filled = Vec::with_capacity(events.len());
    let mut at = 0;
    for event in events.drain(..) {
        filled.extend(grid.split(at, event.start, true).into_iter().map(rest));
        at = event.start + event.len;
        filled.push(event);
    }
    filled.extend(grid.split(at, grid.bar, true).into_iter().map(rest));
    *events = filled;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lessons;
    use crate::song::{parse_voice, Note};
    use crate::timeline::Timeline;

    fn song(meter: Meter, right: &str, left: &str) -> Song {
        let mut song = lessons::built_in().unwrap().remove(0).1;
        song.timeline = Timeline::steady(meter, 60.0);
        song.notes = parse_voice(right, Hand::Right).unwrap().0;
        song.notes.extend(parse_voice(left, Hand::Left).unwrap().0);
        song
    }

    /// Lengths of the events of a voice, rests are negative and ties end with `~`.
    fn lengths(events: &[Event]) -> String {
        let parts = events.iter().map(|e| {
            let sign = if e.heads.is_empty() { "-" } else { "" };
            let tie = if e.tied_to { "~" } else { "" };
            format!("{sign}{}{tie}", e.len)
        });
        parts.collect::<Vec<_>>().join(" ")
    }

    fn bars(meter: Meter, right: &str) -> Vec<String> {
        let score = Score::new(&song(meter, right, "")).unwrap();
        let bars = score.bars.iter().map(|b| lengths(&b.staves[0][0]));
        bars.collect()
    }

    #[test]
    fn writes_note_values_rests_and_ties() {
        let four = Meter::FOUR_FOUR;
        assert_eq!(bars(four, "C4 - C4:2"), ["24 -24 48"]);
        assert_eq!(bars(four, "C4:1.5 C4:0.5 C4:6"), ["36 12 48~", "96"]);
        assert_eq!(bars(four, "C4:0.5 C4:1 C4:0.5 C4:2"), ["12 24 12 48"]);
        // A note across the middle of the bar is split there.
        assert_eq!(bars(four, "C4:1.5 C4:1 C4:1.5"), ["36 12~ 12 12~ 24"]);
        assert_eq!(bars(four, "C4 -:3"), ["24 -24 -48"]);
        assert_eq!(bars(four, "C4:4 -:4 C4:4"), ["96", "-96", "96"]);
        let triplets = "C4:1/3 D4:1/3 E4:1/3 C4:2/3 D4:1/3 C4:2";
        assert_eq!(bars(four, triplets), ["8 8 8 16 8 48"]);
        assert_eq!(bars(Meter::SIX_EIGHT, "C4:1.5 C4:1 C4:0.5"), ["36 24 12"]);
        assert_eq!(bars(Meter::SEVEN_EIGHT, "C4:3.5"), ["48~ 36"]);
        assert_eq!(bars(Meter::TWELVE_EIGHT, "C4:6"), ["144"]);
    }

    #[test]
    fn played_notes_become_simple_rhythms() {
        let mut song = song(Meter::FOUR_FOUR, "C4", "");
        let played = [
            (0.03, 0.8),
            (0.97, 0.45),
            (1.52, 0.4),
            (2.05, 0.9),
            (2.96, 0.9),
        ];
        song.notes = played
            .iter()
            .map(|(start, duration)| Note {
                start: *start,
                duration: *duration,
                pitch: 60,
                hand: Hand::Right,
                finger: None,
            })
            .collect();
        let score = Score::new(&song).unwrap();
        assert_eq!(lengths(&score.bars[0].staves[0][0]), "24 12 12 24 24");
    }

    #[test]
    fn held_notes_get_their_own_voice() {
        let mut song = song(Meter::FOUR_FOUR, "C5 D5 E5 F5", "C3:4");
        let mut held = song.notes[0].clone();
        (held.pitch, held.duration) = (60, 4.0);
        song.notes.push(held);
        let score = Score::new(&song).unwrap();
        assert_eq!(score.clefs, [Clef::Treble, Clef::Bass]);
        let [upper, lower] = &score.bars[0].staves[0];
        assert_eq!(
            (lengths(upper), lengths(lower)),
            ("24 24 24 24".into(), "96".into())
        );
        assert_eq!(lower[0].heads[0].pitch, 60);
    }

    #[test]
    fn empty_bars_at_the_start_are_left_out() {
        let score = Score::new(&song(Meter::THREE_FOUR, "-:6 C4:3", "")).unwrap();
        assert_eq!((score.bars.len(), score.bars[0].number), (1, 3));
    }

    /// Every bar has to add up, whatever the song contains.
    #[test]
    fn all_songs_fill_their_bars() {
        let values = [144, 96, 72, 48, 36, 24, 18, 12, 9, 6, 3, 16, 8];
        for (_, song) in lessons::built_in().unwrap() {
            let score = Score::new(&song).unwrap();
            for bar in &score.bars {
                for voices in &bar.staves {
                    let counted = usize::from(voices[0].is_empty());
                    let mut at = 0;
                    for event in &voices[counted] {
                        assert_eq!(event.start, at, "{} bar {}", song.title, bar.number);
                        at += event.len;
                        let whole_rest = event.heads.is_empty() && event.len == bar.grid.bar;
                        assert!(whole_rest || values.contains(&event.len), "{}", event.len);
                    }
                    assert_eq!(at, bar.grid.bar, "{} bar {}", song.title, bar.number);
                }
            }
            // No note gets lost.
            let written: usize = score
                .bars
                .iter()
                .flat_map(|b| b.staves.iter().flatten().flatten())
                .filter(|e| !e.tied_from)
                .map(|e| e.heads.len())
                .sum();
            assert_eq!(written, song.notes.len(), "{}", song.title);
        }
    }

    #[test]
    fn meter_and_tempo_changes_are_written() {
        let mut song = song(Meter::FOUR_FOUR, "C4:4 C4:6 C4:1.5 C4:1.5 C4:3 C4:2", "");
        song.timeline = Timeline::new(
            vec![
                (0.0, Meter::FOUR_FOUR),
                (4.0, Meter::THREE_FOUR),
                (10.0, Meter::SIX_EIGHT),
            ],
            // Slowing down a little is not marked, the slow part is.
            vec![(0.0, 100.0), (4.0, 95.0), (10.0, 60.0)],
        );
        let score = Score::new(&song).unwrap();
        let written: Vec<String> = score
            .bars
            .iter()
            .map(|b| lengths(&b.staves[0][0]))
            .collect();
        assert_eq!(
            written,
            ["96", "72~", "72", "36 36", "72", "36~ 12 -12 -12"]
        );
        let meters: Vec<bool> = score.bars.iter().map(|b| b.new_meter.is_some()).collect();
        assert_eq!(meters, [true, true, false, true, false, false]);
        let tempos: Vec<Option<f64>> = score
            .bars
            .iter()
            .map(|b| b.new_bpm.map(f64::round))
            .collect();
        assert_eq!(tempos, [None, None, None, Some(60.0), None, None]);
    }

    #[test]
    fn endless_files_are_refused() {
        let mut song = song(Meter::FOUR_FOUR, "C4", "");
        song.notes[0].start = 1e8;
        assert!(Score::new(&song).is_err());
        song.notes.clear();
        assert!(Score::new(&song).is_err());
    }
}
