//! Music theory helpers: German note names, intervals, chords and key detection.

const NAMES: [&str; 12] = [
    "C", "Cis", "D", "Dis", "E", "F", "Fis", "G", "Gis", "A", "B", "H",
];

/// German name of a pitch class (0 = C). Note that "B" is B flat and "H" is B natural.
pub fn class_name(pitch: u8) -> &'static str {
    NAMES[usize::from(pitch % 12)]
}

/// German note name with octave number, where C4 is middle C (MIDI 60).
pub fn note_name(pitch: u8) -> String {
    format!("{}{}", class_name(pitch), i32::from(pitch) / 12 - 1)
}

pub fn is_black(pitch: u8) -> bool {
    matches!(pitch % 12, 1 | 3 | 6 | 8 | 10)
}

/// German name of the interval between two pitches.
pub fn interval_name(a: u8, b: u8) -> String {
    let distance = a.abs_diff(b);
    let name = match distance {
        0 => "gleicher Ton",
        1 => "Halbton",
        2 => "Ganzton",
        3 => "kleine Terz",
        4 => "große Terz",
        5 => "Quarte",
        6 => "Tritonus",
        7 => "Quinte",
        8 => "kleine Sexte",
        9 => "große Sexte",
        10 => "kleine Septime",
        11 => "große Septime",
        12 => "Oktave",
        n => return format!("{n} Halbtöne"),
    };
    name.to_owned()
}

/// Recognises common chords from the currently held pitches.
pub fn chord_name(pitches: &[u8]) -> Option<String> {
    const SHAPES: [(&[u8], &str); 11] = [
        (&[0, 4, 7], "-Dur"),
        (&[0, 3, 7], "-Moll"),
        (&[0, 3, 6], " vermindert"),
        (&[0, 4, 8], " übermäßig"),
        (&[0, 4, 7, 10], "7"),
        (&[0, 4, 7, 11], "maj7"),
        (&[0, 3, 7, 10], "m7"),
        (&[0, 3, 6, 9], "dim7"),
        (&[0, 3, 6, 10], "m7b5"),
        (&[0, 5, 7], "sus4"),
        (&[0, 2, 7], "sus2"),
    ];
    let bass = pitches.iter().min()? % 12;
    let mut classes: Vec<u8> = pitches.iter().map(|p| p % 12).collect();
    classes.sort_unstable();
    classes.dedup();

    // Prefer the bass note as the root, then try the other chord tones.
    let roots = std::iter::once(bass).chain(classes.iter().copied().filter(|c| *c != bass));
    for root in roots {
        let mut shape: Vec<u8> = classes.iter().map(|c| (c + 12 - root) % 12).collect();
        shape.sort_unstable();
        if let Some((_, suffix)) = SHAPES.iter().find(|(s, _)| *s == shape.as_slice()) {
            let root_name = if *suffix == "-Moll" {
                class_name(root).to_lowercase()
            } else {
                class_name(root).to_owned()
            };
            let inversion = if root == bass {
                String::new()
            } else {
                format!(" mit {} im Bass", class_name(bass))
            };
            return Some(format!("{root_name}{suffix}{inversion}"));
        }
    }
    None
}

/// Estimates the key from `(pitch, duration)` pairs with the Krumhansl-Kessler profiles.
pub fn estimate_key(notes: impl Iterator<Item = (u8, f64)>) -> Option<String> {
    const MAJOR: [f64; 12] = [
        6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
    ];
    const MINOR: [f64; 12] = [
        6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
    ];
    let mut weights = [0.0; 12];
    for (pitch, duration) in notes {
        weights[usize::from(pitch % 12)] += duration;
    }
    // Fewer than three different tones do not define a key.
    if weights.iter().filter(|w| **w > 0.0).count() < 3 {
        return None;
    }
    let mut best: Option<(f64, String)> = None;
    for root in 0..12u8 {
        for (profile, is_major) in [(&MAJOR, true), (&MINOR, false)] {
            let rotated: [f64; 12] =
                std::array::from_fn(|class| profile[(class + 12 - usize::from(root)) % 12]);
            let score = correlation(&weights, &rotated);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                let name = if is_major {
                    format!("{}-Dur", class_name(root))
                } else {
                    format!("{}-Moll", class_name(root).to_lowercase())
                };
                best = Some((score, name));
            }
        }
    }
    best.map(|(_, name)| name)
}

fn correlation(a: &[f64; 12], b: &[f64; 12]) -> f64 {
    let mean_a = a.iter().sum::<f64>() / 12.0;
    let mean_b = b.iter().sum::<f64>() / 12.0;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - mean_a) * (y - mean_b);
        aa += (x - mean_a).powi(2);
        bb += (y - mean_b).powi(2);
    }
    if aa * bb > 0.0 {
        ab / (aa * bb).sqrt()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_note_names() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(71), "H4");
        assert_eq!(note_name(70), "B4");
        assert_eq!(note_name(21), "A0");
    }

    #[test]
    fn recognises_chords_and_inversions() {
        assert_eq!(chord_name(&[60, 64, 67]).as_deref(), Some("C-Dur"));
        assert_eq!(chord_name(&[57, 60, 64]).as_deref(), Some("a-Moll"));
        assert_eq!(
            chord_name(&[64, 67, 72]).as_deref(),
            Some("C-Dur mit E im Bass")
        );
        assert_eq!(chord_name(&[55, 59, 62, 65]).as_deref(), Some("G7"));
        assert_eq!(chord_name(&[60, 61, 62]), None);
        assert_eq!(chord_name(&[]), None);
    }

    #[test]
    fn estimates_major_and_minor_keys() {
        let c_major = [60, 62, 64, 65, 67, 64, 60, 67, 60];
        let key = estimate_key(c_major.iter().map(|p| (*p, 1.0)));
        assert_eq!(key.as_deref(), Some("C-Dur"));
        let a_minor = [57, 59, 60, 62, 64, 68, 69, 64, 60, 57, 57];
        let key = estimate_key(a_minor.iter().map(|p| (*p, 1.0)));
        assert_eq!(key.as_deref(), Some("a-Moll"));
        assert_eq!(estimate_key([(60, 1.0)].into_iter()), None);
    }
}
