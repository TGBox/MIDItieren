//! Built-in exercises and songs. All melodies are traditional or in the public domain.

use crate::song::{parse_voice, Hand, Meter, Section, Song};
use anyhow::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Basics,
    Songs,
}

struct Part {
    name: &'static str,
    explanation: &'static str,
    right: &'static str,
    /// Empty when the left hand does not play.
    left: &'static str,
}

struct Lesson {
    category: Category,
    title: &'static str,
    intro: &'static str,
    bpm: f64,
    parts: &'static [Part],
}

const LESSONS: &[Lesson] = &[
    Lesson {
        category: Category::Basics,
        title: "1. Fünf Finger, fünf Töne",
        intro: "Das mittlere C liegt links neben der Zweiergruppe der schwarzen Tasten, etwa in \
                der Mitte des Keyboards. Setz den rechten Daumen (1) auf C4 und leg die übrigen \
                Finger auf die nächsten weißen Tasten: D (2), E (3), F (4), G (5).",
        bpm: 70.0,
        parts: &[
            Part {
                name: "Aufwärts",
                explanation: "Jeder Finger spielt genau eine Taste. Halte jeden Ton, bis der \
                              nächste kommt, dann klingt es gebunden.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:4 | G4:4:5",
                left: "",
            },
            Part {
                name: "Abwärts",
                explanation:
                    "Dieselben Töne rückwärts. Zwischen F und E liegt keine schwarze \
                              Taste, das ist ein Halbton. Alle anderen Schritte hier sind Ganztöne.",
                right: "G4:1:5 F4:1:4 E4:1:3 D4:1:2 | C4:4:1",
                left: "",
            },
            Part {
                name: "Mit Sprüngen",
                explanation: "Jetzt überspringst du Tasten. C nach E ist eine Terz, C nach G eine \
                              Quinte. Die Hand bleibt liegen, nur die Finger bewegen sich.",
                right: "C4:1:1 E4:1:3 D4:1:2 F4:1:4 | E4:1:3 G4:1:5 C4:2:1",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Basics,
        title: "2. Notenlängen und Takt",
        intro: "Im 4/4-Takt zählst du 1-2-3-4. Eine Viertelnote dauert einen Schlag, eine halbe \
                zwei, eine ganze vier. Achtel teilen den Schlag in zwei Hälften: \"1 und 2 und\". \
                Spiel diese Übung im Modus \"Im Takt\".",
        bpm: 70.0,
        parts: &[
            Part {
                name: "Viertel und Halbe",
                explanation: "Auf jeden Klick ein Ton, danach zwei Klicks pro Ton. Zähl laut mit.",
                right:
                    "C4:1:1 C4:1:1 C4:1:1 C4:1:1 | C4:2:1 C4:2:1 | D4:1:2 D4:1:2 D4:2:2 | C4:4:1",
                left: "",
            },
            Part {
                name: "Achtel",
                explanation: "Die zweite Achtel fällt genau zwischen zwei Klicks. Denk \"und\" an \
                              dieser Stelle und werde nicht schneller.",
                right: "C4:0.5:1 C4:0.5:1 D4:1:2 C4:0.5:1 C4:0.5:1 D4:1:2 | \
                        E4:0.5:3 D4:0.5:2 C4:0.5:1 D4:0.5:2 E4:2:3",
                left: "",
            },
            Part {
                name: "Pausen",
                explanation: "Pausen zählen genauso wie Töne. Lass die Taste los und zähl weiter.",
                right: "C4:1:1 - E4:1:3 - | G4:1:5 - C4:2:1",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Basics,
        title: "3. Die C-Dur-Tonleiter",
        intro: "C-Dur besteht nur aus weißen Tasten. Das Muster aller Dur-Tonleitern ist \
                Ganzton, Ganzton, Halbton, Ganzton, Ganzton, Ganzton, Halbton. Acht Töne mit \
                fünf Fingern gehen nur, wenn der Daumen untersetzt.",
        bpm: 70.0,
        parts: &[
            Part {
                name: "Hinauf",
                explanation: "Nach E (Finger 3) wandert der Daumen unter der Hand hindurch auf F. \
                              Danach liegen 2, 3, 4, 5 auf G, A, H, C.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:1 | G4:1:2 A4:1:3 B4:1:4 C5:1:5",
                left: "",
            },
            Part {
                name: "Hinunter",
                explanation: "Wenn der Daumen auf F angekommen ist, setzt der Mittelfinger über \
                              den Daumen hinweg auf E.",
                right: "C5:1:5 B4:1:4 A4:1:3 G4:1:2 | F4:1:1 E4:1:3 D4:1:2 C4:1:1",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Basics,
        title: "4. Drei Akkorde für viele Lieder",
        intro: "Ein Dreiklang besteht aus Grundton, Terz und Quinte. Mit C-Dur, F-Dur und G-Dur \
                kannst du sehr viele Lieder in C-Dur begleiten.",
        bpm: 60.0,
        parts: &[
            Part {
                name: "Zerlegt",
                explanation: "Spiel die Akkordtöne zuerst nacheinander. F-Dur und G-Dur stehen \
                              hier in einer Umkehrung, damit die Hand kaum wandern muss.",
                right: "C4:1:1 E4:1:3 G4:2:5 | C4:1:1 F4:1:3 A4:2:5 | \
                        B3:1:1 D4:1:2 G4:2:5 | C4:1:1 E4:1:3 G4:2:5",
                left: "",
            },
            Part {
                name: "Als Akkorde",
                explanation: "Jetzt alle drei Töne gleichzeitig drücken. C bleibt beim Wechsel \
                              von C-Dur nach F-Dur liegen, G beim Wechsel von G-Dur nach C-Dur.",
                right: "C4+E4+G4:4:135 | C4+F4+A4:4:135 | B3+D4+G4:4:125 | C4+E4+G4:4:135",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Songs,
        title: "Alle meine Entchen",
        intro: "Ein guter Einstieg: Die Melodie steigt die C-Dur-Tonleiter hinauf und kommt in \
                Schritten wieder herunter. Nur das A liegt außerhalb der Fünf-Finger-Lage.",
        bpm: 90.0,
        parts: &[
            Part {
                name: "Alle meine Entchen",
                explanation: "Fünf Töne aufwärts wie in der ersten Übung. Die beiden G sind halbe \
                              Noten und dauern je zwei Schläge.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:4 | G4:2:5 G4:2:5",
                left: "",
            },
            Part {
                name: "Schwimmen auf dem See",
                explanation: "Rück die Hand eine Taste nach rechts, damit der kleine Finger das A \
                              erreicht. Die Zeile kommt zweimal gleich.",
                right:
                    "A4:1:5 A4:1:5 A4:1:5 A4:1:5 | G4:4:4 | A4:1:5 A4:1:5 A4:1:5 A4:1:5 | G4:4:5",
                left: "",
            },
            Part {
                name: "Köpfchen in das Wasser",
                explanation: "Die Hand liegt wieder auf C bis G. Jeder Ton wird mehrmals \
                              angeschlagen, dann geht es einen Schritt tiefer.",
                right: "F4:1:4 F4:1:4 F4:1:4 F4:1:4 | E4:2:3 E4:2:3 | \
                        D4:1:2 D4:1:2 D4:1:2 D4:1:2 | C4:4:1",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Songs,
        title: "Bruder Jakob",
        intro:
            "Jede Zeile wird wiederholt, du lernst also nur vier kurze Motive. Weil alle Zeilen \
                zur selben Harmonie passen, lässt sich das Lied als Kanon spielen.",
        bpm: 95.0,
        parts: &[
            Part {
                name: "Bruder Jakob",
                explanation: "Drei Schritte hinauf und zurück zum C. Das letzte C ist zugleich \
                              der Grundton.",
                right: "C4:1:1 D4:1:2 E4:1:3 C4:1:1 | C4:1:1 D4:1:2 E4:1:3 C4:1:1",
                left: "",
            },
            Part {
                name: "Schläfst du noch?",
                explanation:
                    "Das Motiv setzt auf E fort. Der letzte Ton ist eine halbe Note, also \
                              zwei Schläge lang.",
                right: "E4:1:3 F4:1:4 G4:2:5 | E4:1:3 F4:1:4 G4:2:5",
                left: "",
            },
            Part {
                name: "Hörst du nicht die Glocken?",
                explanation: "Hier kommen Achtel: zwei Töne pro Schlag. Üb diese Stelle langsam, \
                              bevor du sie im Tempo spielst.",
                right: "G4:0.5:4 A4:0.5:5 G4:0.5:4 F4:0.5:3 E4:1:2 C4:1:1 | \
                        G4:0.5:4 A4:0.5:5 G4:0.5:4 F4:0.5:3 E4:1:2 C4:1:1",
                left: "",
            },
            Part {
                name: "Ding dang dong",
                explanation: "Vom C springst du eine Quarte hinunter zum tiefen G und zurück. \
                              Nimm den Ringfinger für C und den Daumen für G.",
                right: "C4:1:4 G3:1:1 C4:2:4 | C4:1:4 G3:1:1 C4:2:4",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Songs,
        title: "Ode an die Freude (Beethoven)",
        intro: "Das Thema aus Beethovens 9. Sinfonie bewegt sich fast nur in Schritten. Drei der \
                vier Teile sind beinahe gleich und unterscheiden sich nur am Ende.",
        bpm: 100.0,
        parts: &[
            Part {
                name: "Teil A",
                explanation: "Am Ende steht eine punktierte Viertel: E dauert anderthalb Schläge, \
                              das folgende D nur einen halben.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | E4:1.5:3 D4:0.5:2 D4:2:2",
                left: "",
            },
            Part {
                name: "Teil A, anderer Schluss",
                explanation: "Wie zuvor, aber der letzte Takt beginnt auf D und endet auf C. \
                              Dadurch klingt die Zeile abgeschlossen.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | D4:1.5:2 C4:0.5:1 C4:2:1",
                left: "",
            },
            Part {
                name: "Teil B",
                explanation: "Der Mittelteil pendelt zwischen D, E und C und enthält Achtel. Am \
                              Ende greift der Daumen zum tiefen G.",
                right: "D4:1:2 D4:1:2 E4:1:3 C4:1:1 | D4:1:2 E4:0.5:3 F4:0.5:4 E4:1:3 C4:1:1 | \
                        D4:1:2 E4:0.5:3 F4:0.5:4 E4:1:3 D4:1:2 | C4:1:1 D4:1:2 G3:2:1",
                left: "",
            },
            Part {
                name: "Schluss",
                explanation: "Der zweite A-Teil kommt unverändert zurück.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | D4:1.5:2 C4:0.5:1 C4:2:1",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Songs,
        title: "Jingle Bells (Refrain)",
        intro: "Der Refrain bleibt ganz in der Fünf-Finger-Lage von C bis G. Die Schwierigkeit \
                liegt in den wiederholten Tönen und im Rhythmus.",
        bpm: 110.0,
        parts: &[
            Part {
                name: "Erste Hälfte",
                explanation:
                    "Kurz, kurz, lang: zwei Viertel und eine Halbe. Im dritten Takt folgt \
                              eine punktierte Viertel mit Achtel. Am Ende steht das offene G.",
                right: "E4:1:3 E4:1:3 E4:2:3 | E4:1:3 E4:1:3 E4:2:3 | \
                        E4:1:3 G4:1:5 C4:1.5:1 D4:0.5:2 | E4:4:3 | \
                        F4:1:4 F4:1:4 F4:1.5:4 F4:0.5:4 | F4:1:4 E4:1:3 E4:1:3 E4:0.5:3 E4:0.5:3 | \
                        E4:1:3 D4:1:2 D4:1:2 E4:1:3 | D4:2:2 G4:2:5",
                left: "",
            },
            Part {
                name: "Zweite Hälfte",
                explanation: "Der Anfang ist gleich. Neu ist der Schluss: G, G, F, D und dann das \
                              lange C als Ziel.",
                right: "E4:1:3 E4:1:3 E4:2:3 | E4:1:3 E4:1:3 E4:2:3 | \
                        E4:1:3 G4:1:5 C4:1.5:1 D4:0.5:2 | E4:4:3 | \
                        F4:1:4 F4:1:4 F4:1.5:4 F4:0.5:4 | F4:1:4 E4:1:3 E4:1:3 E4:0.5:3 E4:0.5:3 | \
                        G4:1:5 G4:1:5 F4:1:4 D4:1:2 | C4:4:1",
                left: "",
            },
        ],
    },
    Lesson {
        category: Category::Songs,
        title: "Ode an die Freude, beidhändig",
        intro:
            "Die rechte Hand kennst du schon. Die linke spielt Basstöne: kleiner Finger (5) auf \
                C3, Daumen (1) auf G3. Üb zuerst jede Hand einzeln, das geht über die Handauswahl.",
        bpm: 80.0,
        parts: &[
            Part {
                name: "Teil A mit Bass",
                explanation: "Der Bass wechselt taktweise zwischen C und G. Beide Hände beginnen \
                              jeden Takt gemeinsam.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | E4:1.5:3 D4:0.5:2 D4:2:2",
                left: "C3:4:5 | G3:4:1 | C3:4:5 | G3:4:1",
            },
            Part {
                name: "Schluss mit Bass",
                explanation: "Im letzten Takt wechselt der Bass in der Mitte von G nach C. Dieser \
                              Schritt heißt Kadenz und macht den Schluss hörbar.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | D4:1.5:2 C4:0.5:1 C4:2:1",
                left: "C3:4:5 | G3:4:1 | C3:4:5 | G3:2:1 C3:2:5",
            },
        ],
    },
];

/// Builds all lessons, in teaching order.
pub fn built_in() -> Result<Vec<(Category, Song)>> {
    LESSONS
        .iter()
        .map(|l| Ok((l.category, build(l)?)))
        .collect()
}

fn build(lesson: &Lesson) -> Result<Song> {
    let meter = Meter::FOUR_FOUR;
    let mut notes = Vec::new();
    let mut sections = Vec::new();
    let mut offset = 0.0;
    for part in lesson.parts {
        let mut voice = parse_voice(part.right, Hand::Right)?;
        voice.extend(parse_voice(part.left, Hand::Left)?);
        let len = voice
            .iter()
            .map(|n| n.start + n.duration)
            .fold(0.0, f64::max);
        for note in &mut voice {
            note.start += offset;
        }
        notes.append(&mut voice);
        sections.push(Section {
            name: part.name.to_owned(),
            explanation: part.explanation.to_owned(),
            start: offset,
            end: offset + len,
        });
        offset += len;
    }
    notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.pitch.cmp(&b.pitch)));
    Ok(Song {
        title: lesson.title.to_owned(),
        intro: lesson.intro.to_owned(),
        bpm: lesson.bpm,
        meter,
        notes,
        sections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lessons_parse_and_fill_whole_bars() {
        let lessons = built_in().unwrap();
        assert_eq!(lessons.len(), LESSONS.len());
        for (_, song) in lessons {
            for section in &song.sections {
                let bars = (section.end - section.start) / song.meter.bar_len();
                assert!(
                    (bars - bars.round()).abs() < 1e-9,
                    "{} / {} has {bars} bars",
                    song.title,
                    section.name
                );
            }
            assert!(song.notes.iter().all(|n| n.finger.is_some()));
        }
    }

    #[test]
    fn both_hands_have_equal_length() {
        for part in LESSONS.iter().flat_map(|l| l.parts) {
            if part.left.is_empty() {
                continue;
            }
            let len = |text, hand| {
                let notes = parse_voice(text, hand).unwrap();
                notes.iter().map(|n| n.duration).sum::<f64>()
            };
            assert_eq!(len(part.right, Hand::Right), len(part.left, Hand::Left));
        }
    }
}
