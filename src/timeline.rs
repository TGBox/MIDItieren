//! Meter and tempo of a song, which may change along the way.

use crate::rhythm::Meter;

/// Distances below this are rounding errors.
const EPSILON: f64 = 1e-6;

/// Bars that share a meter, in quarter notes from the start of the song.
#[derive(Clone, Copy, Debug, PartialEq)]
struct MeterPart {
    start: f64,
    meter: Meter,
    /// Number of the first bar, counted from zero.
    first_bar: u32,
}

/// Part with a constant tempo.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TempoPart {
    start: f64,
    /// Time in seconds at which the part begins.
    time: f64,
    /// Quarter notes per minute.
    bpm: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// Counted from zero.
    pub index: u32,
    pub start: f64,
    /// Bars end early if the meter changes inside them.
    pub end: f64,
    pub meter: Meter,
}

/// Both lists start at zero and are never empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Timeline {
    meters: Vec<MeterPart>,
    tempos: Vec<TempoPart>,
}

impl Timeline {
    /// A song that keeps its meter and tempo.
    pub fn steady(meter: Meter, bpm: f64) -> Self {
        Self {
            meters: vec![MeterPart {
                start: 0.0,
                meter,
                first_bar: 0,
            }],
            tempos: vec![TempoPart {
                start: 0.0,
                time: 0.0,
                bpm: bpm.max(1.0),
            }],
        }
    }

    /// Builds a timeline from changes at given beats. The first meter and tempo count from
    /// the beginning, and later entries win if several are at the same place.
    pub fn new(mut meters: Vec<(f64, Meter)>, mut tempos: Vec<(f64, f64)>) -> Self {
        const DEFAULT_BPM: f64 = 120.0;
        meters.sort_by(|a, b| a.0.total_cmp(&b.0));
        tempos.sort_by(|a, b| a.0.total_cmp(&b.0));
        let first = |start: f64| start < EPSILON;
        let meter = meters.iter().rfind(|m| first(m.0)).or(meters.first());
        let bpm = tempos.iter().rfind(|t| first(t.0)).or(tempos.first());
        let mut line = Self::steady(
            meter.map_or(Meter::FOUR_FOUR, |m| m.1),
            bpm.map_or(DEFAULT_BPM, |t| t.1),
        );
        for (start, meter) in meters.into_iter().filter(|m| !first(m.0)) {
            let last = line.last_meter();
            if start - last.start < EPSILON {
                line.meters.pop();
            }
            let last = line.last_meter();
            if line.meters.is_empty() || meter == last.meter {
                continue;
            }
            let bars = ((start - last.start) / last.meter.bar_len() - EPSILON).ceil();
            line.meters.push(MeterPart {
                start,
                meter,
                first_bar: last.first_bar.saturating_add(bars as u32),
            });
        }
        for (start, bpm) in tempos.into_iter().filter(|t| !first(t.0)) {
            let bpm = bpm.max(1.0);
            let time = line.seconds(start);
            match line.tempos.last_mut() {
                Some(last) if start - last.start < EPSILON => last.bpm = bpm,
                Some(last) if (last.bpm - bpm).abs() < EPSILON => {}
                _ => line.tempos.push(TempoPart { start, time, bpm }),
            }
        }
        line
    }

    fn last_meter(&self) -> MeterPart {
        self.meters[self.meters.len() - 1]
    }

    fn tempo_at(&self, beat: f64) -> TempoPart {
        let after = self.tempos.partition_point(|t| t.start <= beat + EPSILON);
        self.tempos[after.saturating_sub(1)]
    }

    /// Quarter notes per minute at a beat.
    pub fn bpm_at(&self, beat: f64) -> f64 {
        self.tempo_at(beat).bpm
    }

    /// Time in seconds at which a beat sounds in the original tempo.
    pub fn seconds(&self, beat: f64) -> f64 {
        let tempo = self.tempo_at(beat);
        tempo.time + (beat - tempo.start) * 60.0 / tempo.bpm
    }

    /// Inverse of [`Self::seconds`].
    pub fn beat_at(&self, seconds: f64) -> f64 {
        let after = self.tempos.partition_point(|t| t.time <= seconds);
        let tempo = self.tempos[after.saturating_sub(1)];
        tempo.start + (seconds - tempo.time) * tempo.bpm / 60.0
    }

    /// Meter of the first bar.
    pub fn first_meter(&self) -> Meter {
        self.meters[0].meter
    }

    pub fn changes_meter(&self) -> bool {
        self.meters.len() > 1
    }

    pub fn changes_tempo(&self) -> bool {
        self.tempos.len() > 1
    }

    fn bar_in(&self, part: usize, index: u32) -> Bar {
        let MeterPart {
            start,
            meter,
            first_bar,
        } = self.meters[part];
        let start = start + f64::from(index - first_bar) * meter.bar_len();
        let end = start + meter.bar_len();
        let limit = self.meters.get(part + 1).map_or(end, |next| next.start);
        Bar {
            index,
            start,
            end: end.min(limit),
            meter,
        }
    }

    pub fn bar(&self, index: u32) -> Bar {
        let after = self.meters.partition_point(|m| m.first_bar <= index);
        self.bar_in(after.saturating_sub(1), index)
    }

    /// Bar that contains a beat. Beats just before a bar line belong to the next bar.
    pub fn bar_at(&self, beat: f64) -> Bar {
        /// Played notes may come slightly early.
        const EARLY: f64 = 0.01;
        let beat = (beat + EARLY).max(0.0);
        let after = self.meters.partition_point(|m| m.start <= beat);
        let part = after.saturating_sub(1);
        let MeterPart {
            start,
            meter,
            first_bar,
        } = self.meters[part];
        let bars = ((beat - start) / meter.bar_len()) as u32;
        self.bar_in(part, first_bar.saturating_add(bars))
    }

    /// Bars that start at or after the bar of `from` and before `to`.
    pub fn bars(&self, from: f64, to: f64) -> impl Iterator<Item = Bar> + '_ {
        let first = self.bar_at(from).index;
        (first..)
            .map(|index| self.bar(index))
            .take_while(move |bar| bar.start < to - EPSILON)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changing() -> Timeline {
        Timeline::new(
            vec![
                (0.0, Meter::FOUR_FOUR),
                (8.0, Meter::THREE_FOUR),
                (15.5, Meter::SIX_EIGHT),
            ],
            vec![(0.0, 60.0), (8.0, 120.0), (10.0, 30.0)],
        )
    }

    #[test]
    fn bars_follow_the_meter() {
        let line = changing();
        let bars: Vec<(u32, f64, f64)> = line
            .bars(0.0, 20.0)
            .map(|b| (b.index, b.start, b.end))
            .collect();
        // The fifth bar is cut short by the third meter.
        let expected = [
            (0, 0.0, 4.0),
            (1, 4.0, 8.0),
            (2, 8.0, 11.0),
            (3, 11.0, 14.0),
            (4, 14.0, 15.5),
            (5, 15.5, 18.5),
            (6, 18.5, 21.5),
        ];
        assert_eq!(bars, expected);
        for (index, start, end) in expected {
            assert_eq!(line.bar(index).start, start);
            for beat in [start, (start + end) / 2.0, start - 0.005] {
                assert_eq!(line.bar_at(beat).index, index, "{beat}");
            }
        }
    }

    #[test]
    fn time_follows_the_tempo() {
        let line = changing();
        for (beat, seconds) in [(4.0, 4.0), (8.0, 8.0), (10.0, 9.0), (12.0, 13.0)] {
            assert!((line.seconds(beat) - seconds).abs() < 1e-9);
            assert!((line.beat_at(seconds) - beat).abs() < 1e-9);
        }
        assert_eq!((line.bpm_at(8.0), line.bpm_at(50.0)), (120.0, 30.0));
        assert_eq!(line.seconds(-1.0), -1.0);
    }

    #[test]
    fn repeated_and_late_entries_are_merged() {
        let meters = vec![(4.0, Meter::THREE_FOUR), (7.5, Meter::THREE_FOUR)];
        let line = Timeline::new(meters, vec![(2.0, 90.0), (3.0, 90.0)]);
        assert_eq!(line, Timeline::steady(Meter::THREE_FOUR, 90.0));
        let meters = vec![
            (0.0, Meter::FOUR_FOUR),
            (4.0, Meter::THREE_FOUR),
            (4.0, Meter::FOUR_FOUR),
            (8.0, Meter::TWO_FOUR),
        ];
        let line = Timeline::new(meters, vec![]);
        assert_eq!((line.meters.len(), line.bar(2).start), (2, 8.0));
        assert_eq!(line.bar(2).meter, Meter::TWO_FOUR);
        assert_eq!(line.bpm_at(0.0), 120.0);
    }
}
