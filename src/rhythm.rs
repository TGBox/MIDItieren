//! Meters, metronome settings and drum grooves.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    /// Metronome pulses per bar.
    pub pulses: u32,
    /// Length of one pulse in quarter notes.
    pub pulse_len: f64,
    /// Pulses per accent group, unused entries are zero. 7/8 is `[2, 2, 3, 0]`.
    pub groups: [u32; 4],
}

const fn meter(pulses: u32, pulse_len: f64, groups: [u32; 4]) -> Meter {
    Meter {
        pulses,
        pulse_len,
        groups,
    }
}

impl Meter {
    pub const TWO_FOUR: Self = meter(2, 1.0, [2, 0, 0, 0]);
    pub const THREE_FOUR: Self = meter(3, 1.0, [3, 0, 0, 0]);
    pub const FOUR_FOUR: Self = meter(4, 1.0, [4, 0, 0, 0]);
    pub const FIVE_FOUR: Self = meter(5, 1.0, [3, 2, 0, 0]);
    pub const THREE_EIGHT: Self = meter(3, 0.5, [3, 0, 0, 0]);
    pub const SIX_EIGHT: Self = meter(6, 0.5, [3, 3, 0, 0]);
    pub const SEVEN_EIGHT: Self = meter(7, 0.5, [2, 2, 3, 0]);
    pub const NINE_EIGHT: Self = meter(9, 0.5, [3, 3, 3, 0]);
    pub const TWELVE_EIGHT: Self = meter(12, 0.5, [3, 3, 3, 3]);

    pub const ALL: [Self; 9] = [
        Self::TWO_FOUR,
        Self::THREE_FOUR,
        Self::FOUR_FOUR,
        Self::FIVE_FOUR,
        Self::THREE_EIGHT,
        Self::SIX_EIGHT,
        Self::SEVEN_EIGHT,
        Self::NINE_EIGHT,
        Self::TWELVE_EIGHT,
    ];

    /// Meter from the numbers of a time signature.
    pub fn from_signature(numerator: u32, denominator: u32) -> Self {
        let pulse_len = 4.0 / f64::from(denominator.max(1));
        Self::ALL
            .into_iter()
            .find(|m| m.pulses == numerator && m.pulse_len == pulse_len)
            .unwrap_or_else(|| meter(numerator.max(1), pulse_len, [numerator.max(1), 0, 0, 0]))
    }

    pub fn bar_len(self) -> f64 {
        f64::from(self.pulses) * self.pulse_len
    }

    pub fn label(self) -> String {
        format!("{}/{}", self.pulses, (4.0 / self.pulse_len).round())
    }

    /// True for the first pulse of an accent group.
    pub fn starts_group(self, pulse: u32) -> bool {
        let mut start = 0;
        for size in self.groups.into_iter().filter(|s| *s > 0) {
            if pulse == start {
                return true;
            }
            start += size;
        }
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    /// First beat of a bar.
    Accent,
    Beat,
    /// Quiet click between the beats.
    Sub,
    Kick,
    Snare,
    Hat,
    Rim,
}

/// A sound of the metronome, in quarter notes from the start of the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub offset: f64,
    pub drum: Drum,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Subdivision {
    #[default]
    None,
    Eighths,
    Triplets,
    Sixteenths,
    Swing,
}

impl Subdivision {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Eighths,
        Self::Triplets,
        Self::Sixteenths,
        Self::Swing,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Nur Schläge",
            Self::Eighths => "Achtel",
            Self::Triplets => "Triolen",
            Self::Sixteenths => "Sechzehntel",
            Self::Swing => "Swing-Achtel",
        }
    }

    /// Positions between two beats as fractions of a beat.
    fn fractions(self) -> &'static [f64] {
        match self {
            Self::None => &[],
            Self::Eighths => &[0.5],
            Self::Triplets => &[1.0 / 3.0, 2.0 / 3.0],
            Self::Sixteenths => &[0.25, 0.5, 0.75],
            Self::Swing => &[2.0 / 3.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Groove {
    #[default]
    Click,
    Rock,
    Pop,
    Disco,
    Shuffle,
    Swing,
    Bossa,
    Reggae,
    HipHop,
    March,
    Polka,
    Habanera,
    Waltz,
    JazzWaltz,
    Ballad,
    FiveFour,
    SevenEight,
}

/// One bar of a groove. Every character is one equal step, `x` plays the drum.
struct Pattern {
    label: &'static str,
    meter: Meter,
    lines: &'static [(Drum, &'static str)],
}

impl Groove {
    pub const ALL: [Self; 17] = [
        Self::Click,
        Self::Rock,
        Self::Pop,
        Self::Disco,
        Self::Shuffle,
        Self::Swing,
        Self::Bossa,
        Self::Reggae,
        Self::HipHop,
        Self::March,
        Self::Polka,
        Self::Habanera,
        Self::Waltz,
        Self::JazzWaltz,
        Self::Ballad,
        Self::FiveFour,
        Self::SevenEight,
    ];

    pub fn label(self) -> &'static str {
        self.pattern().map_or("Klick", |p| p.label)
    }

    /// Meter the groove is written for, None if it fits every meter.
    pub fn meter(self) -> Option<Meter> {
        self.pattern().map(|p| p.meter)
    }

    pub fn fits(self, meter: Meter) -> bool {
        self.meter().is_none_or(|own| own == meter)
    }

    fn pattern(self) -> Option<Pattern> {
        use Drum::{Hat, Kick, Rim, Snare};
        let pattern = |label, meter, lines| {
            Some(Pattern {
                label,
                meter,
                lines,
            })
        };
        match self {
            Self::Click => None,
            Self::Rock => pattern(
                "Rock",
                Meter::FOUR_FOUR,
                &[(Kick, "x---xx--"), (Snare, "--x---x-"), (Hat, "xxxxxxxx")],
            ),
            Self::Pop => pattern(
                "Pop",
                Meter::FOUR_FOUR,
                &[(Kick, "x--x-x--"), (Snare, "--x---x-"), (Hat, "xxxxxxxx")],
            ),
            Self::Disco => pattern(
                "Disco",
                Meter::FOUR_FOUR,
                &[(Kick, "x-x-x-x-"), (Snare, "--x---x-"), (Hat, "-x-x-x-x")],
            ),
            Self::Shuffle => pattern(
                "Blues-Shuffle",
                Meter::FOUR_FOUR,
                &[
                    (Kick, "x-----x-----"),
                    (Snare, "---x-----x--"),
                    (Hat, "x-xx-xx-xx-x"),
                ],
            ),
            Self::Swing => pattern(
                "Jazz-Swing",
                Meter::FOUR_FOUR,
                &[(Hat, "x--x-xx--x-x"), (Rim, "---x-----x--")],
            ),
            Self::Bossa => pattern(
                "Bossa Nova",
                Meter::FOUR_FOUR,
                &[
                    (Kick, "x-----xxx-----xx"),
                    (Rim, "x-----x-----x---"),
                    (Hat, "x-x-x-x-x-x-x-x-"),
                ],
            ),
            Self::Reggae => pattern(
                "Reggae",
                Meter::FOUR_FOUR,
                &[(Kick, "----x---"), (Rim, "----x---"), (Hat, "x-xxx-xx")],
            ),
            Self::HipHop => pattern(
                "Hip-Hop",
                Meter::FOUR_FOUR,
                &[
                    (Kick, "x------x--x-----"),
                    (Snare, "----x-------x---"),
                    (Hat, "x-x-x-x-x-x-x-x-"),
                ],
            ),
            Self::March => pattern(
                "Marsch",
                Meter::TWO_FOUR,
                &[(Kick, "x-x-"), (Snare, "-x-x")],
            ),
            Self::Polka => pattern(
                "Polka",
                Meter::TWO_FOUR,
                &[(Kick, "x---x---"), (Snare, "--x---xx")],
            ),
            Self::Habanera => pattern(
                "Habanera (Tango)",
                Meter::TWO_FOUR,
                &[(Kick, "x--xx-x-"), (Hat, "x-x-x-x-")],
            ),
            Self::Waltz => pattern("Walzer", Meter::THREE_FOUR, &[(Kick, "x--"), (Hat, "-xx")]),
            Self::JazzWaltz => pattern(
                "Jazz-Walzer",
                Meter::THREE_FOUR,
                &[(Kick, "x--------"), (Hat, "x--x-xx--"), (Rim, "---x-----")],
            ),
            Self::Ballad => pattern(
                "6/8-Ballade",
                Meter::SIX_EIGHT,
                &[(Kick, "x-----"), (Snare, "---x--"), (Hat, "xxxxxx")],
            ),
            Self::FiveFour => pattern(
                "5/4-Groove",
                Meter::FIVE_FOUR,
                &[
                    (Kick, "x--x--x---"),
                    (Snare, "----x---x-"),
                    (Hat, "xxxxxxxxxx"),
                ],
            ),
            Self::SevenEight => pattern(
                "7/8-Groove",
                Meter::SEVEN_EIGHT,
                &[(Kick, "x---x--"), (Snare, "--x---x"), (Hat, "xxxxxxx")],
            ),
        }
    }
}

/// Sounds of one bar, sorted by time. Grooves that do not fit the meter become clicks.
pub fn bar_hits(meter: Meter, groove: Groove, subdivision: Subdivision) -> Vec<Hit> {
    let mut hits = Vec::new();
    if let Some(pattern) = groove.pattern().filter(|p| p.meter == meter) {
        for (drum, steps) in pattern.lines {
            let step_len = meter.bar_len() / steps.len() as f64;
            for (index, _) in steps.match_indices('x') {
                hits.push(Hit {
                    offset: index as f64 * step_len,
                    drum: *drum,
                });
            }
        }
    } else {
        for pulse in 0..meter.pulses {
            let offset = f64::from(pulse) * meter.pulse_len;
            let drum = match (pulse, meter.starts_group(pulse)) {
                (0, _) => Drum::Accent,
                // In eighth-note meters only the groups are felt as beats.
                (_, false) if meter.pulse_len < 1.0 => Drum::Sub,
                _ => Drum::Beat,
            };
            hits.push(Hit { offset, drum });
            // Eighth-note pulses are already subdivided.
            if meter.pulse_len >= 1.0 {
                hits.extend(subdivision.fractions().iter().map(|fraction| Hit {
                    offset: offset + fraction * meter.pulse_len,
                    drum: Drum::Sub,
                }));
            }
        }
    }
    hits.sort_by(|a, b| a.offset.total_cmp(&b.offset));
    hits
}

/// Distance in quarter notes from the closest point a player may aim for.
pub fn grid_offset(position: f64, subdivision: Subdivision) -> f64 {
    let fractions = match subdivision {
        Subdivision::None => Subdivision::Eighths.fractions(),
        other => other.fractions(),
    };
    let beat = position.floor();
    [0.0, 1.0]
        .iter()
        .chain(fractions)
        .map(|fraction| position - beat - fraction)
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
        .unwrap_or_default()
}

/// User settings of the metronome.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metronome {
    pub bpm: u32,
    /// Index into [`Meter::ALL`].
    pub meter: usize,
    pub subdivision: Subdivision,
    pub groove: Groove,
    /// Silent bars after `sounding_bars`; zero keeps the metronome running.
    pub silent_bars: u32,
    pub sounding_bars: u32,
    /// Tempo increase every `ramp_bars` bars; zero keeps the tempo.
    pub ramp_bpm: u32,
    pub ramp_bars: u32,
    pub ramp_target: u32,
}

impl Default for Metronome {
    fn default() -> Self {
        Self {
            bpm: 80,
            meter: 2,
            subdivision: Subdivision::None,
            groove: Groove::Click,
            silent_bars: 0,
            sounding_bars: 2,
            ramp_bpm: 0,
            ramp_bars: 4,
            ramp_target: 120,
        }
    }
}

impl Metronome {
    pub const BPM: std::ops::RangeInclusive<u32> = 30..=240;

    pub fn meter(&self) -> Meter {
        Meter::ALL
            .get(self.meter)
            .copied()
            .unwrap_or(Meter::FOUR_FOUR)
    }

    /// Chooses a meter and drops a groove that no longer fits.
    pub fn set_meter(&mut self, index: usize) {
        self.meter = index;
        if !self.groove.fits(self.meter()) {
            self.groove = Groove::Click;
        }
    }

    /// Chooses a groove together with the meter it needs.
    pub fn set_groove(&mut self, groove: Groove) {
        self.groove = groove;
        let meter = groove.meter();
        if let Some(index) = Meter::ALL.iter().position(|m| Some(*m) == meter) {
            self.meter = index;
        }
    }

    pub fn bpm_in_bar(&self, bar: u32) -> u32 {
        if self.ramp_bpm == 0 || self.ramp_target <= self.bpm {
            return self.bpm.max(1);
        }
        let raised = self.bpm + bar / self.ramp_bars.max(1) * self.ramp_bpm;
        raised.min(self.ramp_target).max(1)
    }

    pub fn is_silent(&self, bar: u32) -> bool {
        let cycle = self.sounding_bars.max(1) + self.silent_bars;
        self.silent_bars > 0 && bar % cycle >= self.sounding_bars.max(1)
    }

    pub fn hits(&self, bar: u32) -> Vec<Hit> {
        if self.is_silent(bar) {
            return Vec::new();
        }
        bar_hits(self.meter(), self.groove, self.subdivision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_fill_every_meter() {
        for meter in Meter::ALL {
            assert_eq!(meter.groups.iter().sum::<u32>(), meter.pulses);
            assert_eq!(
                Meter::from_signature(meter.pulses, (4.0 / meter.pulse_len) as u32),
                meter
            );
        }
        assert_eq!(Meter::from_signature(11, 8).label(), "11/8");
    }

    #[test]
    fn clicks_mark_groups_in_seven_eight() {
        let hits = bar_hits(Meter::SEVEN_EIGHT, Groove::Click, Subdivision::Triplets);
        assert_eq!(hits.len(), 7, "no extra subdivision for eighth pulses");
        let strong: Vec<f64> = hits
            .iter()
            .filter(|h| h.drum != Drum::Sub)
            .map(|h| h.offset)
            .collect();
        assert_eq!(strong, [0.0, 1.0, 2.0]);
    }

    #[test]
    fn grooves_have_clean_steps() {
        for groove in Groove::ALL {
            let Some(pattern) = groove.pattern() else {
                continue;
            };
            for (_, steps) in pattern.lines {
                assert!(steps.chars().all(|c| c == 'x' || c == '-'), "{steps}");
                let per_pulse = steps.len() as f64 / f64::from(pattern.meter.pulses);
                assert_eq!(per_pulse.fract(), 0.0, "{}: {steps}", pattern.label);
            }
            let hits = bar_hits(pattern.meter, groove, Subdivision::None);
            assert!(hits.iter().all(|h| h.offset < pattern.meter.bar_len()));
        }
    }

    #[test]
    fn groove_falls_back_to_clicks_in_other_meters() {
        let hits = bar_hits(Meter::FOUR_FOUR, Groove::Waltz, Subdivision::Eighths);
        assert_eq!(hits.len(), 8);
        assert_eq!(hits[0].drum, Drum::Accent);
    }

    #[test]
    fn metronome_keeps_meter_and_groove_consistent() {
        let mut metronome = Metronome::default();
        metronome.set_groove(Groove::Waltz);
        assert_eq!(metronome.meter(), Meter::THREE_FOUR);
        metronome.set_meter(2);
        assert_eq!(metronome.groove, Groove::Click);
    }

    #[test]
    fn silent_bars_and_tempo_ramp() {
        let metronome = Metronome {
            silent_bars: 1,
            ramp_bpm: 10,
            ramp_target: 95,
            ..Metronome::default()
        };
        let silent: Vec<u32> = (0..6).filter(|b| metronome.is_silent(*b)).collect();
        assert_eq!(silent, [2, 5]);
        let tempos: Vec<u32> = [0, 3, 4, 8].map(|b| metronome.bpm_in_bar(b)).to_vec();
        assert_eq!(tempos, [80, 80, 90, 95]);
    }

    #[test]
    fn grid_offset_uses_the_subdivision() {
        let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} {b}");
        close(grid_offset(1.03, Subdivision::None), 0.03);
        close(grid_offset(1.46, Subdivision::None), -0.04);
        close(grid_offset(0.68, Subdivision::Swing), 0.68 - 2.0 / 3.0);
        close(grid_offset(0.99, Subdivision::Triplets), -0.01);
    }
}
