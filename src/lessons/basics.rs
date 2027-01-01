//! First steps: hand position, note lengths, scales, chords and reading.

use super::{Lesson, Part, LESSON, PART};
use crate::rhythm::Groove;

pub const LESSONS: &[Lesson] = &[
    Lesson {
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
                ..PART
            },
            Part {
                name: "Abwärts",
                explanation:
                    "Dieselben Töne rückwärts. Zwischen F und E liegt keine schwarze \
                              Taste, das ist ein Halbton. Alle anderen Schritte hier sind Ganztöne.",
                right: "G4:1:5 F4:1:4 E4:1:3 D4:1:2 | C4:4:1",
                ..PART
            },
            Part {
                name: "Mit Sprüngen",
                explanation: "Jetzt überspringst du Tasten. C nach E ist eine Terz, C nach G eine \
                              Quinte. Die Hand bleibt liegen, nur die Finger bewegen sich.",
                right: "C4:1:1 E4:1:3 D4:1:2 F4:1:4 | E4:1:3 G4:1:5 C4:2:1",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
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
                ..PART
            },
            Part {
                name: "Achtel",
                explanation: "Die zweite Achtel fällt genau zwischen zwei Klicks. Denk \"und\" an \
                              dieser Stelle und werde nicht schneller.",
                right: "C4:0.5:1 C4:0.5:1 D4:1:2 C4:0.5:1 C4:0.5:1 D4:1:2 | \
                        E4:0.5:3 D4:0.5:2 C4:0.5:1 D4:0.5:2 E4:2:3",
                ..PART
            },
            Part {
                name: "Pausen",
                explanation: "Pausen zählen genauso wie Töne. Lass die Taste los und zähl weiter.",
                right: "C4:1:1 - E4:1:3 - | G4:1:5 - C4:2:1",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "3. Die {C major}-Tonleiter",
        intro: "{C major} besteht nur aus weißen Tasten. Das Muster aller Dur-Tonleitern ist \
                Ganzton, Ganzton, Halbton, Ganzton, Ganzton, Ganzton, Halbton. Acht Töne mit \
                fünf Fingern gehen nur, wenn der Daumen untersetzt.",
        bpm: 70.0,
        parts: &[
            Part {
                name: "Hinauf",
                explanation: "Nach E (Finger 3) wandert der Daumen unter der Hand hindurch auf F. \
                              Danach liegen 2, 3, 4, 5 auf G, A, {B}, C.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:1 | G4:1:2 A4:1:3 B4:1:4 C5:1:5",
                ..PART
            },
            Part {
                name: "Hinunter",
                explanation: "Wenn der Daumen auf F angekommen ist, setzt der Mittelfinger über \
                              den Daumen hinweg auf E.",
                right: "C5:1:5 B4:1:4 A4:1:3 G4:1:2 | F4:1:1 E4:1:3 D4:1:2 C4:1:1",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "4. Drei Akkorde für viele Lieder",
        intro: "Ein Dreiklang besteht aus Grundton, Terz und Quinte. Mit {C major}, {F major} und {G major} \
                kannst du sehr viele Lieder in {C major} begleiten.",
        bpm: 60.0,
        parts: &[
            Part {
                name: "Zerlegt",
                explanation: "Spiel die Akkordtöne zuerst nacheinander. {F major} und {G major} stehen \
                              hier in einer Umkehrung, damit die Hand kaum wandern muss.",
                right: "C4:1:1 E4:1:3 G4:2:5 | C4:1:1 F4:1:3 A4:2:5 | \
                        B3:1:1 D4:1:2 G4:2:5 | C4:1:1 E4:1:3 G4:2:5",
                ..PART
            },
            Part {
                name: "Als Akkorde",
                explanation: "Jetzt alle drei Töne gleichzeitig drücken. C bleibt beim Wechsel \
                              von {C major} nach {F major} liegen, G beim Wechsel von {G major} nach {C major}.",
                right: "C4+E4+G4:4:135 | C4+F4+A4:4:135 | B3+D4+G4:4:125 | C4+E4+G4:4:135",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "5. Moll und Dur unterscheiden",
        intro: "Ob ein Akkord fröhlich oder traurig klingt, entscheidet die Terz. Liegt der \
                mittlere Ton einen Halbton tiefer, wird aus Dur Moll.",
        bpm: 60.0,
        parts: &[
            Part {
                name: "{C major} und {C minor}",
                explanation: "Nur der Mittelfinger wechselt: von E auf die schwarze Taste links \
                              daneben, {Eb}.",
                right: "C4+E4+G4:2 C4+Eb4+G4:2 | C4+E4+G4:4",
                ..PART
            },
            Part {
                name: "{A minor}, {D minor}, {E minor}",
                explanation: "Diese drei Mollakkorde bestehen nur aus weißen Tasten.",
                right: "A3+C4+E4:4 | D4+F4+A4:4 | E4+G4+B4:4 | A3+C4+E4:4",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "6. Die linke Hand",
        intro: "Links wird gespiegelt gezählt: Der kleine Finger (5) liegt auf dem tiefsten Ton, \
                der Daumen (1) auf dem höchsten. Setz den kleinen Finger auf {C3}.",
        bpm: 70.0,
        parts: &[
            Part {
                name: "Fünf Töne links",
                explanation: "Achte darauf, dass auch Ring- und kleiner Finger gleichmäßig laut \
                              spielen.",
                left: "C3:1:5 D3:1:4 E3:1:3 F3:1:2 | G3:4:1 | G3:1:1 F3:1:2 E3:1:3 D3:1:4 | C3:4:5",
                ..PART
            },
            Part {
                name: "Bass aus Grundton und Quinte",
                explanation: "C und G abwechselnd sind die einfachste Begleitung zu {C major}.",
                left: "C3:2:5 G3:2:1 | C3:2:5 G3:2:1 | C3:1:5 G3:1:1 C3:1:5 G3:1:1 | C3:4:5",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "7. Beide Hände zusammen",
        intro: "Der wichtigste Schritt für Anfänger. Spiel sehr langsam und nutz den Warte-Modus, \
                bis die Hände von selbst wissen, wann sie dran sind.",
        bpm: 60.0,
        parts: &[
            Part {
                name: "Gegenbewegung",
                explanation: "Beide Daumen starten in der Mitte und die Hände laufen auseinander. \
                              Beide benutzen immer denselben Finger, das macht es leicht.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:4 | G4:4:5",
                left: "C4:1:1 B3:1:2 A3:1:3 G3:1:4 | F3:4:5",
            },
            Part {
                name: "Parallel",
                explanation: "Gleiche Töne im Abstand einer Oktave. Jetzt spielen verschiedene \
                              Finger gleichzeitig.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:4 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | C4:4:1",
                left: "C3:1:5 D3:1:4 E3:1:3 F3:1:2 | G3:1:1 F3:1:2 E3:1:3 D3:1:4 | C3:4:5",
            },
            Part {
                name: "Melodie und Bass",
                explanation: "Links lange Töne, rechts bewegt. Triff die Eins genau gemeinsam.",
                right: "E4:1:3 D4:1:2 C4:2:1 | D4:1:2 E4:1:3 D4:2:2 | E4:1:3 D4:1:2 C4:1:1 D4:1:2 | C4:4:1",
                left: "C3:4:5 | G3:4:1 | C3:2:5 G3:2:1 | C3:4:5",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "8. Die vier Popakkorde",
        intro: "C, G, {A minor} und F: Mit dieser Folge lassen sich erstaunlich viele Popsongs \
                begleiten. Musiker nennen sie I, V, vi, IV.",
        bpm: 76.0,
        groove: Groove::Pop,
        parts: &[
            Part {
                name: "Ganze Noten",
                explanation: "Rechts die Akkorde, links der Grundton. Die Umkehrungen halten die \
                              Wege kurz.",
                right: "C4+E4+G4:4 | B3+D4+G4:4 | C4+E4+A4:4 | C4+F4+A4:4",
                left: "C3:4 | G2:4 | A2:4 | F2:4",
            },
            Part {
                name: "In Vierteln",
                explanation: "Gleiche Akkorde auf jeden Schlag. Die Hand bleibt locker, der \
                              Impuls kommt aus dem Handgelenk.",
                right: "C4+E4+G4 C4+E4+G4 C4+E4+G4 C4+E4+G4 | B3+D4+G4 B3+D4+G4 B3+D4+G4 B3+D4+G4 | \
                        C4+E4+A4 C4+E4+A4 C4+E4+A4 C4+E4+A4 | C4+F4+A4 C4+F4+A4 C4+F4+A4 C4+F4+A4",
                left: "C3:4 | G2:4 | A2:4 | F2:4",
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "9. Septakkorde",
        intro: "Ein vierter Ton über dem Dreiklang macht den Klang spannender. Der \
                Dominantseptakkord {G7} will sich nach C auflösen.",
        bpm: 60.0,
        parts: &[
            Part {
                name: "{G7} nach C",
                explanation: "Der Ton F in {G7} zieht einen Halbton hinunter zum E.",
                right: "G3+B3+D4+F4:4 | G3+C4+E4:4 | G3+B3+D4+F4:4 | G3+C4+E4:4",
                ..PART
            },
            Part {
                name: "{Cmaj7}, {Dm7}, {Em7}",
                explanation: "Drei Septakkorde aus lauter weißen Tasten, immer im Terzabstand \
                              gegriffen.",
                right: "C4+E4+G4+B4:4 | D4+F4+A4+C5:4 | E4+G4+B4+D5:4 | C4+E4+G4+B4:4",
                ..PART
            },
        ],
        ..LESSON
    },
    Lesson {
        title: "10. Geläufigkeit für die Finger",
        intro: "Kurze Fingerübungen zum Aufwärmen. Gleichmäßig und entspannt ist wichtiger als \
                schnell. Steiger das Tempo erst, wenn es fehlerfrei klappt.",
        bpm: 80.0,
        parts: &[
            Part {
                name: "Wellen",
                explanation: "Terz hinauf, dann in Schritten weiter und zurück.",
                right: "C4:0.5:1 E4:0.5:2 F4:0.5:3 G4:0.5:4 A4:0.5:5 G4:0.5:4 F4:0.5:3 E4:0.5:2 | \
                        D4:0.5:1 F4:0.5:2 G4:0.5:3 A4:0.5:4 B4:0.5:5 A4:0.5:4 G4:0.5:3 F4:0.5:2 | C4:4:1",
                ..PART
            },
            Part {
                name: "Schwache Finger",
                explanation: "Ring- und kleiner Finger wechseln sich ab. Hör auf, sobald es \
                              unangenehm wird.",
                right: "F4:0.5:4 G4:0.5:5 F4:0.5:4 G4:0.5:5 E4:0.5:3 G4:0.5:5 E4:0.5:3 G4:0.5:5 | \
                        D4:0.5:2 G4:0.5:5 D4:0.5:2 G4:0.5:5 C4:2:1",
                ..PART
            },
            Part {
                name: "Beide Hände",
                explanation: "Die Wellenübung im Oktavabstand.",
                right: "C4:0.5:1 D4:0.5:2 E4:0.5:3 F4:0.5:4 G4:0.5:5 F4:0.5:4 E4:0.5:3 D4:0.5:2 | C4:4:1",
                left: "C3:0.5:5 D3:0.5:4 E3:0.5:3 F3:0.5:2 G3:0.5:1 F3:0.5:2 E3:0.5:3 D3:0.5:4 | C3:4:5",
            },
        ],
        ..LESSON
    },
];
