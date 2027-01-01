//! Short original exercises that introduce musical styles.

use super::{Lesson, Part, LESSON, PART};
use crate::rhythm::{Groove, Meter};

pub const LESSONS: &[Lesson] = &[
    Lesson {
        title: "Blues: zwölf Takte",
        intro: "Der Blues besteht aus zwölf Takten und drei Akkorden: {C7}, {F7} und {G7}. Die \
                Achtel werden geswingt. Auf diesem Schema beruhen auch viele Rock-'n'-Roll-Songs.",
        bpm: 96.0,
        fifths: -1,
        groove: Groove::Shuffle,
        parts: &[
            Part {
                name: "Takte 1 bis 4",
                explanation: "Links wandert der Bass: Grundton, Terz, Quinte, Sexte. Rechts nur \
                              kurze Akkorde.",
                right: "E4+Bb4:1 -:3 | E4+Bb4:1 -:3 | E4+Bb4:1 -:1 E4+Bb4:1 -:1 | E4+Bb4:4",
                left: "C3 E3 G3 A3 | Bb3 A3 G3 E3 | C3 E3 G3 A3 | Bb3 A3 G3 E3",
            },
            Part {
                name: "Takte 5 bis 8",
                explanation: "Zwei Takte {F7}, dann zurück nach {C7}. Rechts rutscht die Hand nur \
                              einen Halbton tiefer.",
                right: "Eb4+A4:1 -:3 | Eb4+A4:4 | E4+Bb4:1 -:3 | E4+Bb4:4",
                left: "F2 A2 C3 D3 | Eb3 D3 C3 A2 | C3 E3 G3 A3 | Bb3 A3 G3 E3",
            },
            Part {
                name: "Takte 9 bis 12",
                explanation: "Der Schluss geht über {G7} und {F7} nach Hause und leitet mit {G7} \
                              wieder zum Anfang.",
                right: "F4+B4:4 | Eb4+A4:4 | E4+Bb4:4 | F4+B4:4",
                left: "G2 B2 D3 E3 | F2 A2 C3 D3 | C3 E3 G3 E3 | G2 B2 D3 B2",
            },
            Part {
                name: "Ein Blues-Lick",
                explanation: "Diese Melodie benutzt die Bluestonleiter. {Eb} nach E ist der \
                              typische Schmierer vom Moll- zum Durton.",
                right: "G4:2/3 Bb4:1/3 C5:1 Bb4:2/3 G4:1/3 F4:1 | F4:2/3 F#4:1/3 G4:1 Eb4:2/3 E4:1/3 C4:1",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Boogie-Woogie",
        intro: "Beim Boogie rollt die linke Hand ununterbrochen. Üb sie so lange allein, bis sie \
                von selbst läuft.",
        bpm: 110.0,
        fifths: -1,
        groove: Groove::Shuffle,
        parts: &[
            Part {
                name: "Rollender Bass",
                explanation: "Quinte und Sexte wechseln sich über dem Grundton ab.",
                left: "C3+G3:2/3 C3+G3:1/3 C3+A3:2/3 C3+A3:1/3 C3+G3:2/3 C3+G3:1/3 C3+A3:2/3 C3+A3:1/3 | \
                       F2+C3:2/3 F2+C3:1/3 F2+D3:2/3 F2+D3:1/3 F2+C3:2/3 F2+C3:1/3 F2+D3:2/3 F2+D3:1/3 | \
                       C3+G3:4",
                ..PART
            },
            Part {
                name: "Mit rechter Hand",
                explanation: "Rechts kurze Antworten, während links weiterrollt.",
                right: "-:1 E4+G4:2/3 E4+G4:1/3 -:1 E4+G4:1 | -:1 Eb4+A4:2/3 Eb4+A4:1/3 -:1 Eb4+A4:1 | E4+G4+C5:4",
                left: "C3+G3:2/3 C3+G3:1/3 C3+A3:2/3 C3+A3:1/3 C3+G3:2/3 C3+G3:1/3 C3+A3:2/3 C3+A3:1/3 | \
                       F2+C3:2/3 F2+C3:1/3 F2+D3:2/3 F2+D3:1/3 F2+C3:2/3 F2+C3:1/3 F2+D3:2/3 F2+D3:1/3 | \
                       C3+G3:4",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Rock",
        intro: "Rock lebt von geraden Achteln, kräftigen Bässen und einfachen Akkordfolgen. \
                Typisch ist der Schritt zur Stufe einen Ganzton unter dem Grundton, hier {Bb}.",
        bpm: 110.0,
        fifths: -1,
        groove: Groove::Rock,
        parts: &[
            Part {
                name: "Powerchords",
                explanation: "Grundton und Quinte ohne Terz: weder Dur noch Moll, dafür kräftig.",
                right: "C4+G4:1.5 C4+G4:0.5 C4+G4:2 | Bb3+F4:1.5 Bb3+F4:0.5 Bb3+F4:2 | \
                        F4+C5:1.5 F4+C5:0.5 F4+C5:2 | C4+G4:4",
                left: "C3:0.5 C3:0.5 C3:0.5 C3:0.5 C3:0.5 C3:0.5 C3:0.5 C3:0.5 | \
                       Bb2:0.5 Bb2:0.5 Bb2:0.5 Bb2:0.5 Bb2:0.5 Bb2:0.5 Bb2:0.5 Bb2:0.5 | \
                       F2:0.5 F2:0.5 F2:0.5 F2:0.5 F2:0.5 F2:0.5 F2:0.5 F2:0.5 | C3:4",
            },
            Part {
                name: "Pentatonik-Riff",
                explanation: "Ein Riff ist eine kurze Figur, die sich wiederholt. Diese benutzt \
                              nur die Moll-Pentatonik.",
                right: "C4:0.5 C4:0.5 Eb4:0.5 F4:1 Eb4:0.5 C4:1 | C4:0.5 C4:0.5 Eb4:0.5 F4:0.5 G4:0.5 F4:0.5 Eb4:1 | C4:4",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Popballade",
        intro: "Gebrochene Akkorde tragen eine ruhige Ballade. Mit dem rechten Pedal klingen die \
                Töne ineinander. Tritt es bei jedem Akkordwechsel neu.",
        bpm: 70.0,
        groove: Groove::Pop,
        parts: &[
            Part {
                name: "Fließende Achtel",
                explanation: "{A minor}, F, C, G: rechts laufen die Akkordtöne, links liegt der \
                              Grundton.",
                right: "A3:0.5 C4:0.5 E4:0.5 C4:0.5 A3:0.5 C4:0.5 E4:0.5 C4:0.5 | A3:0.5 C4:0.5 F4:0.5 C4:0.5 A3:0.5 C4:0.5 F4:0.5 C4:0.5 | \
                        G3:0.5 C4:0.5 E4:0.5 C4:0.5 G3:0.5 C4:0.5 E4:0.5 C4:0.5 | G3:0.5 B3:0.5 D4:0.5 B3:0.5 G3:0.5 B3:0.5 D4:0.5 B3:0.5",
                left: "A2:4 | F2:4 | C3:4 | G2:4",
            },
            Part {
                name: "Melodie darüber",
                explanation: "Jetzt übernimmt die linke Hand die Bewegung und rechts singt die \
                              Melodie.",
                right: "E5:2 C5:1 D5:1 | C5:3 A4:1 | G4:2 C5:1 E5:1 | D5:4",
                left: "A2:0.5 E3:0.5 A3:0.5 E3:0.5 A2:0.5 E3:0.5 A3:0.5 E3:0.5 | F2:0.5 C3:0.5 F3:0.5 C3:0.5 F2:0.5 C3:0.5 F3:0.5 C3:0.5 | \
                       C3:0.5 G3:0.5 C4:0.5 G3:0.5 C3:0.5 G3:0.5 C4:0.5 G3:0.5 | G2:0.5 D3:0.5 G3:0.5 D3:0.5 G2:0.5 D3:0.5 G3:0.5 D3:0.5",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Jazz: die II-V-I-Verbindung",
        intro: "{Dm7}, {G7}, {Cmaj7} ist die wichtigste Akkordfolge im Jazz. Spiel die Akkorde eng \
                beieinander, dann bewegt sich immer nur ein Ton.",
        bpm: 90.0,
        groove: Groove::Swing,
        parts: &[
            Part {
                name: "Akkorde und Bass",
                explanation: "Rechts Terz und Septime plus Quinte oder None, links der Grundton.",
                right: "F4+A4+C5:4 | F4+A4+B4:4 | E4+G4+B4:4 | E4+G4+B4:4",
                left: "D3:4 | G2:4 | C3:4 | C3:4",
            },
            Part {
                name: "Walking Bass",
                explanation: "Vier Viertel pro Takt führen von Akkord zu Akkord. Der letzte Ton \
                              leitet jeweils zum nächsten Grundton.",
                right: "F4+A4+C5:4 | F4+A4+B4:4 | E4+G4+B4:4 | E4+G4+B4:4",
                left: "D3 F3 A3 Ab3 | G3 F3 D3 B2 | C3 E3 G3 E3 | C3:4",
            },
            Part {
                name: "Swingende Melodie",
                explanation: "Die Linie läuft durch alle drei Akkorde und landet auf der großen \
                              Terz E.",
                right: "D4:2/3 F4:1/3 A4:2/3 C5:1/3 B4:2/3 A4:1/3 G4:2/3 F4:1/3 | \
                        E4:2/3 F4:1/3 G4:2/3 B4:1/3 A4:2/3 G4:1/3 F4:2/3 D4:1/3 | E4:4",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Bossa Nova",
        intro: "Bossa Nova kommt aus Brasilien und verbindet Samba mit Jazzakkorden. Die Achtel \
                sind gerade, nicht geswingt. Der Bass wiegt ruhig, die Akkorde kommen versetzt.",
        bpm: 120.0,
        groove: Groove::Bossa,
        parts: &[
            Part {
                name: "Bass",
                explanation: "Lang-kurz, lang-kurz zwischen Grundton und Quinte.",
                left: "D3:1.5 A3:0.5 A3:1.5 D3:0.5 | G2:1.5 D3:0.5 D3:1.5 G2:0.5 | C3:1.5 G3:0.5 G3:1.5 C3:0.5 | C3:4",
                ..PART
            },
            Part {
                name: "Akkorde dazu",
                explanation: "Die Akkorde liegen teils auf, teils zwischen den Schlägen.",
                right: "F4+A4+C5:1 -:0.5 F4+A4+C5:1 -:0.5 F4+A4+C5:1 | F4+A4+B4:1 -:0.5 F4+A4+B4:1 -:0.5 F4+A4+B4:1 | \
                        E4+G4+B4:1 -:0.5 E4+G4+B4:1 -:0.5 E4+G4+B4:1 | E4+G4+B4:4",
                left: "D3:1.5 A3:0.5 A3:1.5 D3:0.5 | G2:1.5 D3:0.5 D3:1.5 G2:0.5 | C3:1.5 G3:0.5 G3:1.5 C3:0.5 | C3:4",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Reggae",
        intro: "Im Reggae spielen die Akkorde auf den unbetonten Schlägen zwei und vier, kurz und \
                trocken. Auf der Eins bleibt oft Platz.",
        bpm: 76.0,
        groove: Groove::Reggae,
        parts: &[
            Part {
                name: "Der Skank",
                explanation: "Nur kurz antippen und sofort loslassen.",
                right: "- C4+E4+A4:0.5 -:0.5 - C4+E4+A4:0.5 -:0.5 | - D4+F4+A4:0.5 -:0.5 - D4+F4+A4:0.5 -:0.5 | \
                        - C4+E4+G4:0.5 -:0.5 - B3+D4+G4:0.5 -:0.5 | C4+E4+A4:4",
                ..PART
            },
            Part {
                name: "Mit Basslinie",
                explanation: "Der Bass spielt eine eigene Melodie und lässt Lücken.",
                right: "- C4+E4+A4:0.5 -:0.5 - C4+E4+A4:0.5 -:0.5 | - D4+F4+A4:0.5 -:0.5 - D4+F4+A4:0.5 -:0.5 | C4+E4+A4:4",
                left: "A2:1.5 C3:0.5 E3:1 -:1 | D3:1.5 F3:0.5 A3:1 -:1 | A2:4",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Tango und Habanera",
        intro: "Der Habanera-Rhythmus kam aus Kuba nach Argentinien und prägte den frühen Tango: \
                lang, kurz, mittel, mittel.",
        bpm: 66.0,
        meter: Meter::TWO_FOUR,
        groove: Groove::Habanera,
        parts: &[
            Part {
                name: "Habanera-Bass",
                explanation: "Punktierte Achtel, Sechzehntel, zwei Achtel.",
                left: "A2:0.75 E3:0.25 A3:0.5 E3:0.5 | A2:0.75 E3:0.25 A3:0.5 E3:0.5 | E2:0.75 B2:0.25 E3:0.5 B2:0.5 | A2:2",
                ..PART
            },
            Part {
                name: "Mit Melodie",
                explanation: "{G#} ist der Leitton, der nach A zieht. Er gibt der Melodie ihre \
                              Spannung.",
                right: "E5:0.5 D5:0.25 C5:0.25 B4:0.5 A4:0.5 | C5:1 A4:1 | G#4:0.5 B4:0.5 E5:0.5 D5:0.5 | C5:1 A4:1",
                left: "A2:0.75 E3:0.25 A3:0.5 E3:0.5 | A2:0.75 E3:0.25 A3:0.5 E3:0.5 | E2:0.75 B2:0.25 E3:0.5 B2:0.5 | A2:2",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Klassik: Alberti-Bass",
        intro: "Mozart und Haydn begleiteten viele Melodien mit dieser Figur: unten, oben, Mitte, \
                oben. Die linke Hand bleibt leise, die Melodie singt.",
        bpm: 90.0,
        parts: &[
            Part {
                name: "Die Begleitfigur",
                explanation: "Der kleine Finger liegt auf dem tiefsten Ton, der Daumen kommt auf \
                              jede zweite Achtel.",
                left: "C3:0.5 G3:0.5 E3:0.5 G3:0.5 C3:0.5 G3:0.5 E3:0.5 G3:0.5 | D3:0.5 G3:0.5 F3:0.5 G3:0.5 D3:0.5 G3:0.5 F3:0.5 G3:0.5 | C3:4",
                ..PART
            },
            Part {
                name: "Mit Melodie",
                explanation: "Die Melodie besteht aus Akkordtönen und einem kleinen Lauf abwärts.",
                right: "C5:2 E5:1 G5:1 | F5:1.5 E5:0.5 D5:2 | C5:4",
                left: "C3:0.5 G3:0.5 E3:0.5 G3:0.5 C3:0.5 G3:0.5 E3:0.5 G3:0.5 | D3:0.5 G3:0.5 F3:0.5 G3:0.5 D3:0.5 G3:0.5 F3:0.5 G3:0.5 | C3:4",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Country",
        intro: "Country klingt entspannt und federnd. Der Bass wechselt zwischen Grundton und \
                Quinte, die Melodie benutzt gern die Dur-Pentatonik.",
        bpm: 100.0,
        fifths: 1,
        parts: &[
            Part {
                name: "Wechselbass",
                explanation: "Bass auf eins und drei, Akkord auf zwei und vier.",
                right: "- B3+D4+G4 - B3+D4+G4 | - C4+E4+G4 - C4+E4+G4 | - C4+D4+F#4 - C4+D4+F#4 | B3+D4+G4:4",
                left: "G2 - D3 - | C3 - G2 - | D3 - A2 - | G2:4",
            },
            Part {
                name: "Pentatonischer Lauf",
                explanation: "G, A, {B}, D, E: fünf Töne, die immer passen.",
                right: "G4:0.5 A4:0.5 B4:0.5 D5:0.5 E5:1 D5:1 | B4:0.5 A4:0.5 G4:0.5 E4:0.5 D4:2 | G4:0.5 A4:0.5 B4:1 A4:1 G4:1",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Funk",
        intro: "Funk ist Rhythmus pur: kurze, trockene Töne in Sechzehnteln und viel Luft \
                dazwischen. Die Eins ist das Wichtigste.",
        bpm: 84.0,
        fifths: -4,
        groove: Groove::HipHop,
        parts: &[Part {
            name: "Ein Takt Groove",
            explanation: "Spiel die Figur so lange im Kreis, bis sie ohne Nachdenken läuft.",
            right: "F4+C5:0.5 -:0.75 F4+C5:0.25 -:0.5 Eb4+Bb4:0.5 F4+C5:0.5 -:1 | \
                    F4+C5:0.5 -:0.75 F4+C5:0.25 -:0.5 Ab4+C5:0.5 F4+C5:0.5 -:1",
            left: "F2:1 -:1.5 F2:0.5 Ab2:0.5 Bb2:0.5 | F2:1 -:1.5 C3:0.5 Bb2:0.5 Ab2:0.5",
        }],
        ..LESSON
    },
    Lesson {
        title: "Lateinamerikanischer Montuno",
        intro: "Im Salsa wiederholt das Klavier eine synkopierte Figur, den Montuno. Fast alle \
                Töne liegen zwischen den Schlägen.",
        bpm: 90.0,
        parts: &[Part {
            name: "Montuno in {A minor}",
            explanation: "Zähl die Achtel laut mit. Die meisten Töne liegen zwischen den Schlägen.",
            right: "A4:1 C5:0.5 E5:1 A4:1 C5:0.5 | -:0.5 B4:1 D5:1 G#4:1 B4:0.5 | A4:4",
            left: "A2:1.5 E3:1.5 A2:1 | E2:1.5 B2:1.5 E3:1 | A2:4",
        }],
        ..LESSON
    },
    Lesson {
        title: "Irische Jig",
        intro: "Eine Jig steht im 6/8-Takt und wird getanzt. Die Achtel laufen durch, die erste \
                und vierte ist betont.",
        bpm: 130.0,
        meter: Meter::SIX_EIGHT,
        fifths: 1,
        parts: &[Part {
            name: "Tanz in G",
            explanation: "Jeder Dreierpack beginnt mit einem Akzent, dann fliegt die Hand weiter.",
            right: "G4:0.5 B4:0.5 D5:0.5 G5:0.5 D5:0.5 B4:0.5 | A4:0.5 C5:0.5 E5:0.5 D5:0.5 C5:0.5 A4:0.5 | \
                    G4:0.5 B4:0.5 D5:0.5 E5:0.5 D5:0.5 B4:0.5 | A4:0.5 B4:0.5 A4:0.5 G4:1.5",
            left: "G2:1.5 G2:1.5 | A2:1.5 D3:1.5 | G2:1.5 E3:1.5 | D3:1.5 G2:1.5",
        }],
        ..LESSON
    },
];
