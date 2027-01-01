//! Sheet music lessons. They open in the sheet view.

use super::{Lesson, Part, LESSON, PART};
use crate::rhythm::Meter;

const SHEET: Lesson = Lesson {
    sheet: true,
    bpm: 60.0,
    ..LESSON
};

pub const LESSONS: &[Lesson] = &[
    Lesson {
        title: "1. Das Notensystem",
        intro: "Noten stehen auf fünf Linien oder in den Zwischenräumen. Je höher die Note, desto \
                weiter rechts liegt die Taste. Gelesen wird von links nach rechts.",
        parts: &[
            Part {
                name: "Schritte",
                explanation: "Linie, Zwischenraum, Linie: Jeder Schritt ist die nächste weiße \
                              Taste. Das mittlere {C4} hat eine eigene Hilfslinie.",
                right: "C4 D4 E4 F4 | G4 F4 E4 D4 | C4:4",
                ..PART
            },
            Part {
                name: "Sprünge",
                explanation: "Von Linie zu Linie oder von Zwischenraum zu Zwischenraum überspringst \
                              du eine weiße Taste. Das ist eine Terz.",
                right: "E4 G4 E4 G4 | F4 A4 F4 A4 | G4 B4 G4 E4 | C4:4",
                ..PART
            },
        ],
        ..SHEET
    },
    Lesson {
        title: "2. Linien und Zwischenräume",
        intro: "Im Violinschlüssel heißen die Linien von unten E, G, {B}, D, F. Die Zwischenräume \
                heißen F, A, C, E.",
        parts: &[
            Part {
                name: "Die Linien",
                explanation: "Spiel jede Linie von unten nach oben und wieder zurück.",
                right: "E4 G4 B4 D5 | F5 D5 B4 G4 | E4:4",
                ..PART
            },
            Part {
                name: "Die Zwischenräume",
                explanation: "Vier Töne: F, A, C, E. Zusammen ergeben sie das Wort FACE.",
                right: "F4 A4 C5 E5 | E5 C5 A4 F4 | F4:4",
                ..PART
            },
            Part {
                name: "Gemischt",
                explanation: "Lies immer ein bis zwei Noten voraus, statt jede einzeln zu suchen.",
                right: "G4 A4 B4 G4 | C5 B4 A4 G4 | E4 F4 G4 D5 | C5:4",
                ..PART
            },
        ],
        ..SHEET
    },
    Lesson {
        title: "3. Der Bassschlüssel",
        intro: "Die linke Hand steht meist im Bassschlüssel. Seine zwei Punkte umschließen die \
                Linie von {F3}. Die Linien heißen von unten G, {B}, D, F, A.",
        parts: &[
            Part {
                name: "Rund um das tiefe C",
                explanation: "{C3} liegt im zweiten Zwischenraum von unten.",
                left: "C3 D3 E3 F3 | G3 F3 E3 D3 | C3:4",
                ..PART
            },
            Part {
                name: "Linien im Bass",
                explanation: "Von {G2} bis {A3}, immer eine Terz weiter.",
                left: "G2 B2 D3 F3 | A3 F3 D3 B2 | G2:4",
                ..PART
            },
        ],
        ..SHEET
    },
    Lesson {
        title: "4. Notenwerte lesen",
        intro: "Die Form zeigt die Länge: hohl ohne Hals ist eine ganze, hohl mit Hals eine halbe, \
                gefüllt eine Viertelnote. Fähnchen oder Balken machen Achtel daraus, zwei davon \
                Sechzehntel. Ein Punkt verlängert um die Hälfte.",
        parts: &[
            Part {
                name: "Ganze bis Achtel",
                explanation: "Zähl laut: Die ganze Note bekommt vier Schläge, jedes Achtelpaar \
                              einen.",
                right: "G4:4 | G4:2 G4:2 | G4 G4 G4 G4 | G4:0.5 G4:0.5 G4:0.5 G4:0.5 G4:0.5 G4:0.5 G4:0.5 G4:0.5",
                ..PART
            },
            Part {
                name: "Punktierte Noten",
                explanation: "Halbe mit Punkt: drei Schläge. Viertel mit Punkt: anderthalb.",
                right: "G4:3 E4 | G4:1.5 A4:0.5 G4:2 | E4:1.5 F4:0.5 G4:1.5 E4:0.5 | C4:4",
                ..PART
            },
            Part {
                name: "Pausenzeichen",
                explanation: "Jeder Notenwert hat ein eigenes Pausenzeichen. Die halbe Pause liegt \
                              auf der Linie, die ganze hängt darunter.",
                right: "G4 - G4 - | G4:2 -:2 | G4:0.5 -:0.5 G4:0.5 -:0.5 G4 - | C4:4",
                ..PART
            },
        ],
        ..SHEET
    },
    Lesson {
        title: "5. Vorzeichen: {G major} und {F major}",
        intro: "Kreuze oder b am Zeilenanfang gelten für das ganze Stück und in allen Oktaven. \
                Ein Kreuz steht für {G major}, ein b für {F major}.",
        fifths: 1,
        parts: &[
            Part {
                name: "Ein Kreuz",
                explanation: "Das Kreuz steht auf der Linie von F. Jedes F wird zu {F#}, der \
                              schwarzen Taste rechts daneben.",
                right: "G4 A4 B4 C5 | D5 E5 F#5 G5 | F#5 D5 B4 A4 | G4:4",
                ..PART
            },
            Part {
                name: "Auflösungszeichen",
                explanation: "Das Auflösungszeichen hebt ein Vorzeichen bis zum nächsten \
                              Taktstrich auf.",
                right: "F#4 G4 F4 E4 | F#4 A4 G4:2 | G4 F4 E4 D4 | G4:4",
                ..PART
            },
        ],
        ..SHEET
    },
    Lesson {
        title: "6. Beide Systeme gleichzeitig",
        intro: "Klaviernoten bestehen aus zwei Systemen: oben meist die rechte Hand, unten die \
                linke. Was genau übereinander steht, erklingt gleichzeitig.",
        meter: Meter::THREE_FOUR,
        parts: &[
            Part {
                name: "Lange Bassnoten",
                explanation: "Such zuerst die linke Hand, dann spiel rechts darüber.",
                right: "E4 F4 G4 | G4:2 E4 | D4 E4 F4 | E4:3",
                left: "C3:3 | C3:3 | G2:3 | C3:3",
            },
            Part {
                name: "Walzerbegleitung",
                explanation: "Links kommt auf die Eins der Bass, auf zwei und drei ein Zweiklang.",
                right: "G4:2 E4 | D4:3 | F4:2 D4 | C4:3",
                left: "C3 E3+G3 E3+G3 | G2 D3+F3 D3+F3 | G2 B2+F3 B2+F3 | C3 E3+G3 E3+G3",
            },
        ],
        ..SHEET
    },
];
