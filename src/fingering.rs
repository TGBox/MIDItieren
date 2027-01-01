//! Suggests fingerings for passages without one.
//!
//! Single-note lines are solved with dynamic programming over the comfortable spans
//! between finger pairs (after Parncutt et al., 1997). Chords use fixed hand shapes.

use crate::music;
use crate::song::{Hand, Note, CHORD_EPSILON};

/// Spans in semitones from a lower to a higher finger of the right hand:
/// practical, comfortable and relaxed minimum, then relaxed, comfortable and
/// practical maximum.
fn spans(low: usize, high: usize) -> [i32; 6] {
    match (low, high) {
        (1, 2) => [-5, -3, 1, 5, 8, 10],
        (1, 3) => [-4, -2, 3, 7, 10, 12],
        (1, 4) => [-3, -1, 5, 9, 12, 14],
        (1, 5) => [-1, 1, 7, 10, 13, 15],
        (2, 3) => [1, 1, 1, 2, 3, 5],
        (2, 4) => [1, 1, 3, 4, 5, 7],
        (2, 5) => [2, 2, 5, 6, 8, 10],
        (3, 4) => [1, 1, 1, 2, 2, 4],
        (3, 5) => [1, 1, 3, 4, 5, 7],
        _ => [1, 1, 1, 2, 3, 5],
    }
}

/// Cost of moving from finger `a` to finger `b` over `distance` semitones.
fn step_cost(a: usize, b: usize, distance: i32) -> i32 {
    if a == b {
        return if distance == 0 { 0 } else { 14 };
    }
    if distance == 0 {
        return 6;
    }
    let (span, d) = if a < b {
        (spans(a, b), distance)
    } else {
        (spans(b, a), -distance)
    };
    let outside = |low: i32, high: i32| (low - d).max(d - high).max(0);
    outside(span[2], span[3]) + 2 * outside(span[1], span[4]) + 20 * outside(span[0], span[5])
}

fn finger_cost(finger: usize, pitch: u8) -> i32 {
    match (finger, music::is_black(pitch)) {
        (1, true) => 5,
        (5, true) => 2,
        (4, _) => 1,
        _ => 0,
    }
}

/// Fills in missing fingers. Notes must be sorted by start time.
pub fn suggest(notes: &mut [Note]) {
    for hand in [Hand::Left, Hand::Right] {
        let indices: Vec<usize> = (0..notes.len())
            .filter(|i| notes[*i].hand == hand)
            .collect();
        let mut line: Vec<usize> = Vec::new();
        let mut position = 0;
        while position < indices.len() {
            let start = notes[indices[position]].start;
            let size = indices[position..]
                .iter()
                .take_while(|i| notes[**i].start - start < CHORD_EPSILON)
                .count();
            let chord = &indices[position..position + size];
            if size == 1 {
                line.push(chord[0]);
            } else {
                finger_line(notes, &line, hand);
                line.clear();
                finger_chord(notes, chord, hand);
            }
            position += size;
        }
        finger_line(notes, &line, hand);
    }
}

fn finger_chord(notes: &mut [Note], chord: &[usize], hand: Hand) {
    let mut sorted = chord.to_vec();
    sorted.sort_by_key(|i| notes[*i].pitch);
    let spread = match (sorted.first(), sorted.last()) {
        (Some(low), Some(high)) => notes[*high].pitch - notes[*low].pitch,
        _ => return,
    };
    let fingers: &[u8] = match (sorted.len(), spread) {
        (2, 0..=2) => &[1, 2],
        (2, 3..=5) => &[1, 3],
        (2, _) => &[1, 5],
        (3, _) => &[1, 3, 5],
        (4, _) => &[1, 2, 3, 5],
        (5, _) => &[1, 2, 3, 4, 5],
        // More notes than fingers, usually an arrangement for several players.
        _ => return,
    };
    if hand == Hand::Left {
        sorted.reverse();
    }
    for (index, finger) in sorted.into_iter().zip(fingers) {
        notes[index].finger.get_or_insert(*finger);
    }
}

fn finger_line(notes: &mut [Note], line: &[usize], hand: Hand) {
    const BLOCKED: i32 = 10_000;
    // The left hand mirrors the right one.
    let sign = if hand == Hand::Right { 1 } else { -1 };
    let own_cost = |index: usize, finger: usize| match notes[index].finger {
        Some(fixed) if usize::from(fixed) != finger => BLOCKED,
        _ => finger_cost(finger, notes[index].pitch),
    };
    let Some(first) = line.first() else {
        return;
    };
    let mut costs: [i32; 5] = std::array::from_fn(|f| own_cost(*first, f + 1));
    let mut history: Vec<[usize; 5]> = Vec::with_capacity(line.len());
    for pair in line.windows(2) {
        let (from, to) = (&notes[pair[0]], &notes[pair[1]]);
        let distance = sign * (i32::from(to.pitch) - i32::from(from.pitch));
        // A rest leaves time to move the hand.
        let has_rest = to.start - (from.start + from.duration) > 0.4;
        let mut next = [0; 5];
        let mut origin = [0; 5];
        for finger in 0..5 {
            let (cost, best) = (0..5)
                .map(|previous| {
                    let step = step_cost(previous + 1, finger + 1, distance);
                    (
                        costs[previous] + if has_rest { step / 4 } else { step },
                        previous,
                    )
                })
                .min()
                .unwrap_or_default();
            next[finger] = cost + own_cost(pair[1], finger + 1);
            origin[finger] = best;
        }
        costs = next;
        history.push(origin);
    }
    let mut finger = (0..5).min_by_key(|f| costs[*f]).unwrap_or_default();
    for (position, index) in line.iter().enumerate().rev() {
        notes[*index].finger = u8::try_from(finger + 1).ok();
        if position > 0 {
            finger = history[position - 1][finger];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::parse_voice;

    fn fingers(text: &str, hand: Hand) -> Vec<u8> {
        let (mut notes, _) = parse_voice(text, hand).unwrap();
        suggest(&mut notes);
        notes.iter().filter_map(|n| n.finger).collect()
    }

    #[test]
    fn five_finger_position_uses_neighbouring_fingers() {
        assert_eq!(fingers("C4 D4 E4 F4 G4", Hand::Right), [1, 2, 3, 4, 5]);
        assert_eq!(fingers("C3 D3 E3 F3 G3", Hand::Left), [5, 4, 3, 2, 1]);
    }

    #[test]
    fn scale_passes_the_thumb_under() {
        let scale = fingers("C4 D4 E4 F4 G4 A4 B4 C5", Hand::Right);
        assert_eq!(scale.len(), 8);
        assert!(scale.windows(2).all(|p| p[0] != p[1]));
        assert!(scale[1..7].contains(&1), "{scale:?}");
    }

    #[test]
    fn repeated_notes_keep_the_finger_and_given_fingers_stay() {
        assert_eq!(fingers("G4 G4 G4", Hand::Right)[1..], [1, 1]);
        assert_eq!(fingers("C4:1:2 D4 E4", Hand::Right), [2, 3, 4]);
    }

    #[test]
    fn chords_use_hand_shapes() {
        assert_eq!(fingers("C4+E4+G4", Hand::Right), [1, 3, 5]);
        assert_eq!(fingers("C3+E3+G3", Hand::Left), [5, 3, 1]);
    }
}
