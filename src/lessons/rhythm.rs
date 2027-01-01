//! Exercises for meters and rhythms.

use super::{Lesson, Part, LESSON, PART};
use crate::rhythm::{Groove, Meter};

pub const LESSONS: &[Lesson] = &[
    Lesson {
        title: "2/4-Takt: Marsch",
        intro: "Zwei Schläge pro Takt, die Eins ist schwer, die Zwei leicht. Zum Marschieren: \
                links, rechts.",
        bpm: 100.0,
        meter: Meter::TWO_FOUR,
        groove: Groove::March,
        parts: &[
            Part {
                name: "Bass und Nachschlag",
                explanation: "Links der Bass auf den Schlag, rechts der Akkord genau dazwischen.",
                right: "-:0.5 E4+G4:0.5 -:0.5 E4+G4:0.5 | -:0.5 D4+G4:0.5 -:0.5 D4+G4:0.5 | \
                        -:0.5 E4+G4:0.5 -:0.5 E4+G4:0.5 | E4+G4:2",
                left: "C3 G2 | B2 G2 | C3 G2 | C3:2",
            },
            Part {
                name: "Marschmelodie",
                explanation: "Die punktierte Achtel mit Sechzehntel gibt dem Marsch seinen Schwung.",
                right: "C4:0.75 C4:0.25 E4:1 | G4:0.75 G4:0.25 E4:1 | F4:0.5 E4:0.5 D4:0.5 E4:0.5 | C4:2",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "3/4-Takt: Walzer",
        intro: "Drei Schläge, betont ist nur die Eins: EINS zwei drei. Der Bass spielt die Eins, \
                die Akkorde zwei und drei.",
        bpm: 110.0,
        meter: Meter::THREE_FOUR,
        groove: Groove::Waltz,
        parts: &[
            Part {
                name: "Begleitung links",
                explanation: "Der Bass klingt voll, die beiden Akkorde danach leicht und kurz.",
                left: "C3 E3+G3 E3+G3 | C3 E3+G3 E3+G3 | G2 D3+F3 D3+F3 | C3 E3+G3 E3+G3",
                ..PART
            },
            Part {
                name: "Mit Melodie",
                explanation: "Die Melodie singt in langen Tönen über der Begleitung.",
                right: "G4:3 | E4:2 G4 | F4:2 D4 | E4:3",
                left: "C3 E3+G3 E3+G3 | C3 E3+G3 E3+G3 | G2 D3+F3 D3+F3 | C3 E3+G3 E3+G3",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "6/8-Takt: Wiegen",
        intro: "Sechs Achtel in zwei Gruppen: EINS zwei drei VIER fünf sechs. Man fühlt zwei \
                große Schwünge pro Takt.",
        bpm: 80.0,
        meter: Meter::SIX_EIGHT,
        groove: Groove::Ballad,
        parts: &[
            Part {
                name: "Gebrochene Akkorde",
                explanation: "Betone die erste und vierte Achtel.",
                right: "C4:0.5 E4:0.5 G4:0.5 C5:0.5 G4:0.5 E4:0.5 | A3:0.5 C4:0.5 E4:0.5 A4:0.5 E4:0.5 C4:0.5 | \
                        F4:0.5 A4:0.5 C5:0.5 F5:0.5 C5:0.5 A4:0.5 | G4:0.5 B4:0.5 D5:0.5 G4:1.5",
                ..PART
            },
            Part {
                name: "Lang und kurz",
                explanation: "Viertel und Achtel im Wechsel ergeben den typischen Schaukelrhythmus.",
                right: "G4:1 E4:0.5 G4:1 E4:0.5 | F4:1 D4:0.5 F4:1 D4:0.5 | E4:1 C4:0.5 D4:1 B3:0.5 | C4:3",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "5/4-Takt",
        intro: "Fünf Schläge fühlst du am besten als 3 + 2: EINS zwei drei VIER fünf. Bekannt ist \
                der Takt aus dem Jazz.",
        bpm: 120.0,
        meter: Meter::FIVE_FOUR,
        groove: Groove::FiveFour,
        parts: &[
            Part {
                name: "Drei plus zwei",
                explanation: "Links markiert der Bass die Schläge eins und vier.",
                right: "A4 C5 E5 D5:2 | A4 C5 E5 D5:2 | G4 B4 D5 C5:2 | A4:5",
                left: "A2:3 E3:2 | A2:3 E3:2 | G2:3 D3:2 | A2:5",
            },
            Part {
                name: "Mit Achteln",
                explanation: "Die Drei zerfällt in Achtel, die Zwei bleibt ruhig.",
                right: "A4:0.5 B4:0.5 C5:0.5 B4:0.5 A4 E5 D5 | A4:0.5 B4:0.5 C5:0.5 B4:0.5 A4 G4 E4 | A4:5",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "7/8-Takt",
        intro: "Sieben Achtel, gruppiert als 2 + 2 + 3: EINS zwei EINS zwei EINS zwei drei. \
                Häufig in der Musik des Balkans.",
        bpm: 90.0,
        meter: Meter::SEVEN_EIGHT,
        groove: Groove::SevenEight,
        parts: &[
            Part {
                name: "Kurz, kurz, lang",
                explanation: "Zwei Viertel und eine punktierte Viertel. Hör auf die Betonungen \
                              des Metronoms.",
                right: "D4:1 F4:1 A4:1.5 | G4:1 F4:1 D4:1.5 | C4:1 E4:1 G4:1.5 | D4:3.5",
                ..PART
            },
            Part {
                name: "Durchgehende Achtel",
                explanation: "Betone jeweils den ersten Ton der Gruppen.",
                right: "D4:0.5 E4:0.5 F4:0.5 E4:0.5 A4:0.5 G4:0.5 F4:0.5 | \
                        D4:0.5 E4:0.5 F4:0.5 E4:0.5 G4:0.5 F4:0.5 E4:0.5 | D4:1 A3:1 D4:1.5",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "12/8-Takt",
        intro: "Vier Schläge, jeder in drei Achtel geteilt. So klingen langsame Blues- und \
                Rock-'n'-Roll-Balladen.",
        bpm: 90.0,
        meter: Meter::TWELVE_EIGHT,
        parts: &[Part {
            name: "Triolische Ballade",
            explanation: "Rechts laufen gleichmäßige Akkorde, links kommt der Bass auf jeden \
                          Schlag.",
            right: "C4+E4+G4:0.5 C4+E4+G4:0.5 C4+E4+G4:0.5 C4+E4+G4:0.5 C4+E4+G4:0.5 C4+E4+G4:0.5 \
                    C4+E4+A4:0.5 C4+E4+A4:0.5 C4+E4+A4:0.5 C4+E4+A4:0.5 C4+E4+A4:0.5 C4+E4+A4:0.5 | \
                    C4+F4+A4:0.5 C4+F4+A4:0.5 C4+F4+A4:0.5 C4+F4+A4:0.5 C4+F4+A4:0.5 C4+F4+A4:0.5 \
                    B3+D4+G4:0.5 B3+D4+G4:0.5 B3+D4+G4:0.5 B3+D4+G4:0.5 B3+D4+G4:0.5 B3+D4+G4:0.5 | \
                    C4+E4+G4:6",
            left: "C3:3 A2:3 | F2:3 G2:3 | C3:6",
        }],
        ..LESSON
    },
    Lesson {
        title: "Punktierte Rhythmen",
        intro: "Ein Punkt verlängert die Note um die Hälfte. Die kurze Note danach gehört zum \
                nächsten Schlag: lang, kurz-lang, kurz-lang.",
        bpm: 76.0,
        parts: &[
            Part {
                name: "Punktierte Viertel",
                explanation: "Zähl \"eins und zwei UND\". Auf das letzte \"und\" kommt die Achtel.",
                right: "C4:1.5 D4:0.5 E4:1.5 F4:0.5 | G4:1.5 F4:0.5 E4:2 | D4:1.5 E4:0.5 F4:1.5 D4:0.5 | C4:4",
                ..PART
            },
            Part {
                name: "Punktierte Achtel",
                explanation: "Drei Sechzehntel lang, eine kurz. Das klingt zackig, fast wie ein \
                              Galopp.",
                right: "C4:0.75 D4:0.25 E4:0.75 F4:0.25 G4:2 | G4:0.75 F4:0.25 E4:0.75 D4:0.25 C4:2",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Triolen",
        intro: "Drei gleich lange Töne auf einen Schlag. Sprich \"Tri-o-le\" gleichmäßig auf jeden \
                Klick.",
        bpm: 66.0,
        parts: &[
            Part {
                name: "Achteltriolen",
                explanation: "Im Metronom kannst du dir die Unterteilung \"Triolen\" dazuschalten.",
                right: "C4:1/3 D4:1/3 E4:1/3 F4 C4:1/3 D4:1/3 E4:1/3 F4 | \
                        G4:1/3 F4:1/3 E4:1/3 D4 G4:1/3 F4:1/3 E4:1/3 D4 | C4:4",
                ..PART
            },
            Part {
                name: "Achtel gegen Triolen",
                explanation: "Der Wechsel zwischen zwei und drei Tönen pro Schlag ist die \
                              eigentliche Schwierigkeit.",
                right: "C4:0.5 E4:0.5 C4:1/3 D4:1/3 E4:1/3 C4:0.5 E4:0.5 C4:1/3 D4:1/3 E4:1/3 | \
                        F4:0.5 D4:0.5 F4:1/3 E4:1/3 D4:1/3 C4:2",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Sechzehntel",
        intro: "Vier Töne pro Schlag. Zähl \"1 e und e, 2 e und e\". Beginn sehr langsam.",
        bpm: 60.0,
        parts: &[
            Part {
                name: "Gerade Sechzehntel",
                explanation: "Alle vier Töne gleich laut und gleich lang.",
                right: "C4:0.25 D4:0.25 E4:0.25 F4:0.25 G4 F4:0.25 E4:0.25 D4:0.25 E4:0.25 C4 | \
                        E4:0.25 F4:0.25 G4:0.25 E4:0.25 D4:0.25 E4:0.25 F4:0.25 D4:0.25 C4:2",
                ..PART
            },
            Part {
                name: "Achtel und zwei Sechzehntel",
                explanation: "Lang, kurz, kurz und umgekehrt kurz, kurz, lang.",
                right: "C4:0.5 D4:0.25 E4:0.25 F4:0.5 E4:0.25 D4:0.25 C4:0.5 D4:0.25 E4:0.25 G4 | \
                        G4:0.25 F4:0.25 E4:0.5 F4:0.25 E4:0.25 D4:0.5 C4:2",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Synkopen",
        intro: "Synkopen betonen die Zeit zwischen den Schlägen und halten über den Schlag hinweg. \
                Fast jeder Popsong lebt davon.",
        bpm: 80.0,
        groove: Groove::Pop,
        parts: &[
            Part {
                name: "Kurz, lang, kurz",
                explanation: "Der lange Ton beginnt auf \"und\" und klingt über die Zwei.",
                right: "C4:0.5 E4:1 G4:0.5 E4:2 | D4:0.5 F4:1 A4:0.5 F4:2 | C4:0.5 E4:1 G4:0.5 C5:2",
                ..PART
            },
            Part {
                name: "Vorgezogene Akkorde",
                explanation: "Der zweite Akkord kommt eine Achtel früher als erwartet. Links \
                              bleibt auf dem Schlag.",
                right: "C4+E4+G4:1.5 C4+F4+A4:2.5 | B3+D4+G4:1.5 C4+E4+G4:2.5",
                left: "C3:2 F2:2 | G2:2 C3:2",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "Swing-Achtel",
        intro: "Im Swing sind Achtel nicht gleich lang: Die erste dauert zwei Drittel, die zweite \
                ein Drittel des Schlags. Stell dir eine Triole vor, bei der die mittlere Note fehlt.",
        bpm: 100.0,
        groove: Groove::Swing,
        parts: &[Part {
            name: "Lang-kurz",
            explanation: "Hör auf das Becken im Rhythmus: ding, ding-a, ding, ding-a.",
            right: "C4:2/3 D4:1/3 E4:2/3 G4:1/3 A4:2/3 G4:1/3 E4 | D4:2/3 E4:1/3 G4:2/3 E4:1/3 C4:2",
            ..PART
        }],
        ..LESSON
    },
    Lesson {
        title: "Zwei gegen drei",
        intro: "Rechts drei Töne, links zwei in derselben Zeit. Der gemeinsame Rhythmus klingt \
                wie \"lang, kurz-kurz, lang\". Erst jede Hand allein, dann sehr langsam zusammen.",
        bpm: 50.0,
        parts: &[Part {
            name: "Triolen über Achteln",
            explanation: "Die linke zweite Achtel fällt genau zwischen den zweiten und dritten \
                          Ton rechts.",
            right: "E4:1/3 F4:1/3 G4:1/3 E4:1/3 F4:1/3 G4:1/3 E4:1/3 F4:1/3 G4:1/3 E4 | C4:4",
            left: "C3:0.5 G3:0.5 C3:0.5 G3:0.5 C3:0.5 G3:0.5 C3 | C3:4",
        }],
        ..LESSON
    },
];
