//! Songs. All melodies are traditional or in the public domain, arrangements are simplified.

use super::{Category, Lesson, Part, LESSON, PART};
use crate::rhythm::{Groove, Meter};

pub const LESSONS: &[(Category, Lesson)] = &[
    (Category::Folk,
    Lesson {
        title: "Alle meine Entchen",
        intro: "Ein guter Einstieg: Die Melodie steigt die {C major}-Tonleiter hinauf und kommt in \
                Schritten wieder herunter. Nur das A liegt außerhalb der Fünf-Finger-Lage.",
        bpm: 90.0,
        parts: &[
            Part {
                name: "Alle meine Entchen",
                explanation: "Fünf Töne aufwärts wie in der ersten Übung. Die beiden G sind halbe \
                              Noten und dauern je zwei Schläge.",
                right: "C4:1:1 D4:1:2 E4:1:3 F4:1:4 | G4:2:5 G4:2:5",
                ..PART
            },
            Part {
                name: "Schwimmen auf dem See",
                explanation: "Rück die Hand eine Taste nach rechts, damit der kleine Finger das A \
                              erreicht. Die Zeile kommt zweimal gleich.",
                right:
                    "A4:1:5 A4:1:5 A4:1:5 A4:1:5 | G4:4:4 | A4:1:5 A4:1:5 A4:1:5 A4:1:5 | G4:4:5",
                ..PART
            },
            Part {
                name: "Köpfchen in das Wasser",
                explanation: "Die Hand liegt wieder auf C bis G. Jeder Ton wird mehrmals \
                              angeschlagen, dann geht es einen Schritt tiefer.",
                right: "F4:1:4 F4:1:4 F4:1:4 F4:1:4 | E4:2:3 E4:2:3 | \
                        D4:1:2 D4:1:2 D4:1:2 D4:1:2 | C4:4:1",
                ..PART
            },
        ],
        ..LESSON
    }),
    (Category::Folk,
    Lesson {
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
                ..PART
            },
            Part {
                name: "Schläfst du noch?",
                explanation:
                    "Das Motiv setzt auf E fort. Der letzte Ton ist eine halbe Note, also \
                              zwei Schläge lang.",
                right: "E4:1:3 F4:1:4 G4:2:5 | E4:1:3 F4:1:4 G4:2:5",
                ..PART
            },
            Part {
                name: "Hörst du nicht die Glocken?",
                explanation: "Hier kommen Achtel: zwei Töne pro Schlag. Üb diese Stelle langsam, \
                              bevor du sie im Tempo spielst.",
                right: "G4:0.5:4 A4:0.5:5 G4:0.5:4 F4:0.5:3 E4:1:2 C4:1:1 | \
                        G4:0.5:4 A4:0.5:5 G4:0.5:4 F4:0.5:3 E4:1:2 C4:1:1",
                ..PART
            },
            Part {
                name: "Ding dang dong",
                explanation: "Vom C springst du eine Quarte hinunter zum tiefen G und zurück. \
                              Nimm den Ringfinger für C und den Daumen für G.",
                right: "C4:1:4 G3:1:1 C4:2:4 | C4:1:4 G3:1:1 C4:2:4",
                ..PART
            },
        ],
        ..LESSON
    }),
    (Category::Folk, Lesson {
 title: "Hänschen klein",
 intro: "Kinderlied in der Fünf-Finger-Lage. Typisch sind die fallenden Terzen am Anfang: G nach E und F nach D.",
 bpm: 100.0,
 parts: &[
 Part { name: "Hänschen klein", explanation: "Zweimal dieselbe Figur, beim zweiten Mal einen Ton tiefer. Danach die ersten fünf Töne aufwärts.", right: "G4 E4 E4:2 | F4 D4 D4:2 | C4 D4 E4 F4 | G4 G4 G4:2", ..PART },
 Part { name: "Stock und Hut", explanation: "Gleicher Anfang, der Schluss springt über den C-Dreiklang.", right: "G4 E4 E4:2 | F4 D4 D4:2 | C4 E4 G4 G4 | C4:4", ..PART },
 Part { name: "Aber Mutter weinet sehr", explanation: "Tonwiederholungen auf D und E, am Ende jeweils ein Schritt aufwärts.", right: "D4 D4 D4 D4 | D4 E4 F4:2 | E4 E4 E4 E4 | E4 F4 G4:2", ..PART },
 Part { name: "Schluss", explanation: "Die zweite Zeile kommt unverändert zurück.", right: "G4 E4 E4:2 | F4 D4 D4:2 | C4 E4 G4 G4 | C4:4", ..PART },
 ],
 ..LESSON
 }),
    (Category::Folk, Lesson {
 title: "Summ, summ, summ",
 intro: "Kurzes Lied im 2/4-Takt. Die Achtel fliegen wie die Biene, die Viertel geben Halt.",
 bpm: 90.0,
 meter: Meter::TWO_FOUR,
 parts: &[
 Part { name: "Summ, summ, summ", explanation: "Drei Töne abwärts, dann vier Achtel um das D herum.", right: "G4 F4 | E4:2 | D4:0.5 E4:0.5 F4:0.5 D4:0.5 | C4:2", ..PART },
 Part { name: "Ei, wir tun dir nichts zuleide", explanation: "Durchgehende Achtel. Die beiden Hälften sind gleich.", right: "E4:0.5 F4:0.5 G4:0.5 E4:0.5 | D4:0.5 E4:0.5 F4:0.5 D4:0.5 | E4:0.5 F4:0.5 G4:0.5 E4:0.5 | D4:0.5 E4:0.5 F4:0.5 D4:0.5", ..PART },
 Part { name: "Schluss", explanation: "Der Anfang kehrt zurück.", right: "G4 F4 | E4:2 | D4:0.5 E4:0.5 F4:0.5 D4:0.5 | C4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::Folk, Lesson {
 title: "Morgen kommt der Weihnachtsmann",
 intro: "Dieselbe Melodie kennst du als \"Twinkle, Twinkle, Little Star\". Mozart schrieb Variationen darüber.",
 bpm: 96.0,
 parts: &[
 Part { name: "Erste Zeile", explanation: "Sprung von C nach G, dann Schritt für Schritt hinunter.", right: "C4 C4 G4 G4 | A4 A4 G4:2 | F4 F4 E4 E4 | D4 D4 C4:2", left: "C3:4 | F3:2 C3:2 | F3:2 C3:2 | G2:2 C3:2" },
 Part { name: "Mittelteil", explanation: "Zweimal dieselbe absteigende Linie.", right: "G4 G4 F4 F4 | E4 E4 D4:2 | G4 G4 F4 F4 | E4 E4 D4:2", left: "C3:2 F3:2 | C3:2 G2:2 | C3:2 F3:2 | C3:2 G2:2" },
 Part { name: "Schluss", explanation: "Wie die erste Zeile.", right: "C4 C4 G4 G4 | A4 A4 G4:2 | F4 F4 E4 E4 | D4 D4 C4:2", left: "C3:4 | F3:2 C3:2 | F3:2 C3:2 | G2:2 C3:2" },
 ],
 ..LESSON
 }),
    (Category::Folk, Lesson {
 title: "O du lieber Augustin",
 intro: "Wiener Lied im Dreivierteltakt. Betone nur die Eins.",
 bpm: 120.0,
 meter: Meter::THREE_FOUR,
 groove: Groove::Waltz,
 parts: &[
 Part { name: "O du lieber Augustin", explanation: "Der erste Ton ist punktiert, danach drei schnelle Achtel.", right: "G4:1.5 A4:0.5 G4:0.5 F4:0.5 | E4 C4 C4 | D4 G3 G3 | E4 C4 C4", ..PART },
 Part { name: "Alles ist hin", explanation: "Gleicher Anfang, der Schluss landet auf dem langen C.", right: "G4:1.5 A4:0.5 G4:0.5 F4:0.5 | E4 C4 C4 | D4 G3 G3 | C4:3", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "London Bridge",
 intro: "Englisches Kinderlied. Der punktierte Anfang gibt den Schwung.",
 bpm: 100.0,
 parts: &[
 Part { name: "London Bridge is falling down", explanation: "Achte auf die punktierte Viertel am Anfang.", right: "G4:1.5 A4:0.5 G4 F4 | E4 F4 G4:2 | D4 E4 F4:2 | E4 F4 G4:2", ..PART },
 Part { name: "My fair lady", explanation: "Am Ende ein Sprung vom D zum G und zurück nach Hause.", right: "G4:1.5 A4:0.5 G4 F4 | E4 F4 G4:2 | D4:2 G4:2 | E4 C4:3", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Mary Had a Little Lamb",
 intro: "Nur vier verschiedene Töne. Gut geeignet, um zum ersten Mal beide Hände zu kombinieren.",
 bpm: 100.0,
 parts: &[
 Part { name: "Erste Hälfte", explanation: "Die Melodie pendelt zwischen E und C. Links liegen ganze Noten.", right: "E4 D4 C4 D4 | E4 E4 E4:2 | D4 D4 D4:2 | E4 G4 G4:2", left: "C3:4 | C3:4 | G2:4 | C3:4" },
 Part { name: "Zweite Hälfte", explanation: "Fast gleich, am Ende geht es in Schritten nach C.", right: "E4 D4 C4 D4 | E4 E4 E4 E4 | D4 D4 E4 D4 | C4:4", left: "C3:4 | C3:4 | G2:4 | C3:4" },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Row, Row, Row Your Boat",
 intro: "Kanon im 6/8-Takt. Jeder Takt hat zwei Schwünge wie zwei Ruderschläge.",
 bpm: 70.0,
 meter: Meter::SIX_EIGHT,
 parts: &[
 Part { name: "Row your boat", explanation: "Lange Töne, dann der wiegende Wechsel aus Viertel und Achtel.", right: "C4:1.5 C4:1.5 | C4:1 D4:0.5 E4:1.5 | E4:1 D4:0.5 E4:1 F4:0.5 | G4:3", ..PART },
 Part { name: "Merrily", explanation: "Der {C major}-Dreiklang von oben nach unten, jeder Ton dreimal.", right: "C5:0.5 C5:0.5 C5:0.5 G4:0.5 G4:0.5 G4:0.5 | E4:0.5 E4:0.5 E4:0.5 C4:0.5 C4:0.5 C4:0.5 | G4:1 F4:0.5 E4:1 D4:0.5 | C4:3", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Old MacDonald",
 intro: "Das Lied steht in {G major}, kommt aber ohne {F#} aus. Die Melodie ist fast rein pentatonisch.",
 bpm: 110.0,
 fifths: 1,
 parts: &[
 Part { name: "Old MacDonald had a farm", explanation: "Vom G hinunter zum D und zurück.", right: "G4 G4 G4 D4 | E4 E4 D4:2 | B4 B4 A4 A4 | G4:3 -", ..PART },
 Part { name: "And on his farm", explanation: "Die Zeile wiederholt sich wörtlich.", right: "G4 G4 G4 D4 | E4 E4 D4:2 | B4 B4 A4 A4 | G4:3 -", ..PART },
 Part { name: "With a moo moo here", explanation: "Tonwiederholungen auf G, der Rhythmus macht die Musik.", right: "D4:0.5 D4:0.5 G4 G4 G4 | D4:0.5 D4:0.5 G4 G4:2 | G4:0.5 G4:0.5 G4 G4:0.5 G4:0.5 G4 | G4:0.5 G4:0.5 G4:0.5 G4:0.5 G4 G4", ..PART },
 Part { name: "Schluss", explanation: "Der Anfang zum Abschluss.", right: "G4 G4 G4 D4 | E4 E4 D4:2 | B4 B4 A4 A4 | G4:4", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "When the Saints Go Marching In",
 intro: "Spiritual aus New Orleans und Jazz-Klassiker. Jede Zeile beginnt nach einer Pause auf der Zwei.",
 bpm: 120.0,
 groove: Groove::Swing,
 parts: &[
 Part { name: "Oh when the saints", explanation: "C, E, F, G: eine Frage, die zweimal gestellt wird.", right: "- C4 E4 F4 | G4:4 | - C4 E4 F4 | G4:4", ..PART },
 Part { name: "Go marching in", explanation: "Die Melodie fällt über E und C und bleibt auf D offen stehen.", right: "- C4 E4 F4 | G4:2 E4:2 | C4:2 E4:2 | D4:4", ..PART },
 Part { name: "I want to be in that number", explanation: "Der Höhepunkt liegt auf G, danach geht es nach F.", right: "- E4 E4 D4 | C4:3 C4 | E4:2 G4 G4 | F4:4", ..PART },
 Part { name: "Schluss", explanation: "Ruhige halbe Noten führen nach Hause.", right: "-:2 E4 F4 | G4:2 E4:2 | C4:2 D4:2 | C4:4", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Oh! Susanna",
 intro: "Amerikanisches Lied von Stephen Foster (1848). Es beginnt mit einem Auftakt aus zwei Achteln.",
 bpm: 120.0,
 parts: &[
 Part { name: "I come from Alabama", explanation: "Der Auftakt C, D gehört noch nicht zum ersten vollen Takt.", right: "-:3 C4:0.5 D4:0.5 | E4 G4 G4:1.5 A4:0.5 | G4 E4 C4:1.5 D4:0.5 | E4 E4 D4 C4 | D4:3 C4:0.5 D4:0.5", ..PART },
 Part { name: "With my banjo", explanation: "Gleiche Melodie, aber der Schluss endet auf C.", right: "E4 G4 G4:1.5 A4:0.5 | G4 E4 C4:1.5 D4:0.5 | E4 E4 D4 D4 | C4:4", ..PART },
 Part { name: "Oh! Susanna", explanation: "Der Refrain springt hinauf zum F und A.", right: "F4:2 F4:2 | A4 A4:2 A4 | G4 G4 E4 C4 | D4:3 C4:0.5 D4:0.5", ..PART },
 Part { name: "Schluss", explanation: "Die zweite Zeile kehrt zurück.", right: "E4 G4 G4:1.5 A4:0.5 | G4 E4 C4:1.5 D4:0.5 | E4 E4 D4 D4 | C4:4", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Yankee Doodle",
 intro: "Amerikanisches Marschlied. Im Refrain wandert die Melodie unter das mittlere C.",
 bpm: 120.0,
 parts: &[
 Part { name: "Erste Strophe", explanation: "Gleichmäßige Viertel, am Ende ein Lauf vom F abwärts.", right: "C4 C4 D4 E4 | C4 E4 D4:2 | C4 C4 D4 E4 | C4:2 B3:2", ..PART },
 Part { name: "Strophenende", explanation: "Der Lauf führt über {B} und G zurück zum C.", right: "C4 C4 D4 E4 | F4 E4 D4 C4 | B3 G3 A3 B3 | C4:2 C4:2", ..PART },
 Part { name: "Yankee Doodle, keep it up", explanation: "Punktierte Viertel wechseln mit geraden Vierteln.", right: "A3:1.5 B3:0.5 A3 G3 | A3 B3 C4:2 | G3:1.5 A3:0.5 G3 F3 | E3:2 G3:2", ..PART },
 Part { name: "Schluss", explanation: "Noch einmal der punktierte Rhythmus, dann der Abschluss auf C.", right: "A3:1.5 B3:0.5 A3 G3 | A3 B3 C4 A3 | G3 C4 B3 D4 | C4:2 C4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Auld Lang Syne",
 intro: "Schottisches Abschiedslied zum Jahreswechsel. {F major}, aber das {Bb} kommt gar nicht vor: Die Melodie ist pentatonisch.",
 bpm: 84.0,
 fifths: -1,
 parts: &[
 Part { name: "Should auld acquaintance", explanation: "Auftakt auf C, dann der wiegende punktierte Rhythmus.", right: "-:3 C4 | F4:1.5 F4:0.5 F4 A4 | G4:1.5 F4:0.5 G4 A4 | F4:1.5 F4:0.5 A4 C5 | D5:3 D5", ..PART },
 Part { name: "And never brought to mind", explanation: "Vom hohen D wieder hinunter zum F.", right: "C5:1.5 A4:0.5 A4 F4 | G4:1.5 F4:0.5 G4 A4 | F4:1.5 D4:0.5 D4 C4 | F4:3 D5", ..PART },
 Part { name: "For auld lang syne", explanation: "Der Refrain beginnt oben.", right: "C5:1.5 A4:0.5 A4 F4 | G4:1.5 F4:0.5 G4 D5 | C5:1.5 A4:0.5 A4 C5 | D5:3 D5", ..PART },
 Part { name: "Schluss", explanation: "Gleiche Zeile wie am Ende der Strophe.", right: "C5:1.5 A4:0.5 A4 F4 | G4:1.5 F4:0.5 G4 A4 | F4:1.5 D4:0.5 D4 C4 | F4:4", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Amazing Grace",
 intro: "Hymne im Dreivierteltakt, {G major}. Die Melodie benutzt nur fünf Töne.",
 bpm: 80.0,
 meter: Meter::THREE_FOUR,
 fifths: 1,
 parts: &[
 Part { name: "Amazing grace", explanation: "Auftakt D, dann die schnellen Töne {B} und G.", right: "-:2 D4 | G4:2 B4:0.5 G4:0.5 | B4:2 A4 | G4:2 E4 | D4:2 D4", left: "-:3 | G2:3 | G2:3 | C3:3 | G2:3" },
 Part { name: "That saved a wretch", explanation: "Gleicher Beginn, aber die Zeile steigt zum hohen D.", right: "G4:2 B4:0.5 G4:0.5 | B4:2 A4 | D5:3 | -:2 B4", left: "G2:3 | G2:3 | D3:3 | D3:3" },
 Part { name: "I once was lost", explanation: "Der Höhepunkt. Von D geht es in zwei Wellen hinunter.", right: "D5:2 B4:0.5 G4:0.5 | B4:2 A4 | G4:2 E4 | D4:2 D4", left: "G2:3 | G2:3 | C3:3 | G2:3" },
 Part { name: "But now I see", explanation: "Ruhiger Schluss auf dem Grundton G.", right: "G4:2 B4:0.5 G4:0.5 | B4:2 A4 | G4:3 | G4:3", left: "G2:3 | D3:3 | G2:3 | G2:3" },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Greensleeves",
 intro: "Englische Melodie aus dem 16. Jahrhundert in {A minor}. {G#} ist der Leitton zum A.",
 bpm: 66.0,
 meter: Meter::SIX_EIGHT,
 parts: &[
 Part { name: "Erste Zeile", explanation: "Auftakt auf A. Der punktierte Rhythmus lang, kurz, mittel kehrt ständig wieder.", right: "-:2.5 A4:0.5 | C5:1 D5:0.5 E5:0.75 F5:0.25 E5:0.5 | D5:1 B4:0.5 G4:0.75 A4:0.25 B4:0.5 | C5:1 A4:0.5 A4:0.75 G#4:0.25 A4:0.5 | B4:1 G#4:0.5 E4:1 A4:0.5", ..PART },
 Part { name: "Zweite Zeile", explanation: "Gleicher Beginn, der Schluss geht über {G#} und {F#} nach A.", right: "C5:1 D5:0.5 E5:0.75 F5:0.25 E5:0.5 | D5:1 B4:0.5 G4:0.75 A4:0.25 B4:0.5 | C5:0.75 B4:0.25 A4:0.5 G#4:0.75 F#4:0.25 G#4:0.5 | A4:3", ..PART },
 Part { name: "Refrain", explanation: "Die Melodie springt hinauf zum hohen G.", right: "G5:1.5 G5:0.75 F#5:0.25 E5:0.5 | D5:1 B4:0.5 G4:0.75 A4:0.25 B4:0.5 | C5:1 A4:0.5 A4:0.75 G#4:0.25 A4:0.5 | B4:1 G#4:0.5 E4:1.5", ..PART },
 Part { name: "Schluss", explanation: "Noch einmal das hohe G, dann die Schlusswendung.", right: "G5:1.5 G5:0.75 F#5:0.25 E5:0.5 | D5:1 B4:0.5 G4:0.75 A4:0.25 B4:0.5 | C5:0.75 B4:0.25 A4:0.5 G#4:0.75 F#4:0.25 G#4:0.5 | A4:3", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Drunken Sailor",
 intro: "Seemannslied in D dorisch: klingt nach Moll, hat aber ein {B} statt {Bb}.",
 bpm: 120.0,
 meter: Meter::TWO_FOUR,
 groove: Groove::Polka,
 parts: &[
 Part { name: "What shall we do", explanation: "Tonwiederholungen auf A, dann der d-Moll-Dreiklang abwärts.", right: "A4:0.5 A4:0.25 A4:0.25 A4:0.5 A4:0.25 A4:0.25 | A4:0.5 D4:0.5 F4:0.5 A4:0.5 | G4:0.5 G4:0.25 G4:0.25 G4:0.5 G4:0.25 G4:0.25 | G4:0.5 C4:0.5 E4:0.5 G4:0.5", ..PART },
 Part { name: "Early in the morning", explanation: "Hinauf zum hohen D und im Lauf zurück.", right: "A4:0.5 A4:0.25 A4:0.25 A4:0.5 A4:0.25 A4:0.25 | A4:0.5 B4:0.5 C5:0.5 D5:0.5 | C5:0.5 A4:0.5 G4:0.5 E4:0.5 | D4:1 D4:1", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Sur le pont d'Avignon",
 intro: "Französisches Tanzlied. Kurze Motive, die jeweils einen Ton höher wiederholt werden.",
 bpm: 100.0,
 parts: &[
 Part { name: "Sur le pont", explanation: "C C C, D D D, dann der Lauf zum G und der Sprung zurück.", right: "C4 C4 C4:2 | D4 D4 D4:2 | E4 F4 G4 C4 | B3 C4 D4 G3", ..PART },
 Part { name: "Schluss", explanation: "Gleicher Anfang, der Schluss endet auf C.", right: "C4 C4 C4:2 | D4 D4 D4:2 | E4 F4 G4 C4 | D4 B3 C4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::World, Lesson {
 title: "Au clair de la lune",
 intro: "Französisches Abendlied mit sehr kleinem Tonumfang. Gut, um gleichmäßigen Anschlag zu üben.",
 bpm: 90.0,
 parts: &[
 Part { name: "Erste Zeile", explanation: "Nur C, D und E.", right: "C4 C4 C4 D4 | E4:2 D4:2 | C4 E4 D4 D4 | C4:4", left: "C3:4 | C3:2 G2:2 | C3:2 G2:2 | C3:4" },
 Part { name: "Mittelteil", explanation: "Die Melodie sinkt unter das mittlere C bis zum G.", right: "D4 D4 D4 D4 | A3:2 A3:2 | D4 C4 B3 A3 | G3:4", ..PART },
 Part { name: "Schluss", explanation: "Die erste Zeile kommt zurück.", right: "C4 C4 C4 D4 | E4:2 D4:2 | C4 E4 D4 D4 | C4:4", left: "C3:4 | C3:2 G2:2 | C3:2 G2:2 | C3:4" },
 ],
 ..LESSON
 }),
    (Category::Christmas,
    Lesson {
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
                ..PART
            },
            Part {
                name: "Zweite Hälfte",
                explanation: "Der Anfang ist gleich. Neu ist der Schluss: G, G, F, D und dann das \
                              lange C als Ziel.",
                right: "E4:1:3 E4:1:3 E4:2:3 | E4:1:3 E4:1:3 E4:2:3 | \
                        E4:1:3 G4:1:5 C4:1.5:1 D4:0.5:2 | E4:4:3 | \
                        F4:1:4 F4:1:4 F4:1.5:4 F4:0.5:4 | F4:1:4 E4:1:3 E4:1:3 E4:0.5:3 E4:0.5:3 | \
                        G4:1:5 G4:1:5 F4:1:4 D4:1:2 | C4:4:1",
                ..PART
            },
        ],
        ..LESSON
    }),
    (Category::Christmas, Lesson {
 title: "Stille Nacht",
 intro: "Das bekannteste Weihnachtslied, 1818 von Franz Xaver Gruber komponiert. Spiel es ruhig und gebunden.",
 bpm: 66.0,
 meter: Meter::SIX_EIGHT,
 parts: &[
 Part { name: "Stille Nacht, heilige Nacht", explanation: "Der wiegende Rhythmus: lang, ganz kurz, kurz, lang.", right: "G4:0.75 A4:0.25 G4:0.5 E4:1.5 | G4:0.75 A4:0.25 G4:0.5 E4:1.5 | D5:1 D5:0.5 B4:1.5 | C5:1 C5:0.5 G4:1.5", left: "C3:1.5 G3:1.5 | C3:1.5 G3:1.5 | G2:1.5 G2:1.5 | C3:1.5 C3:1.5" },
 Part { name: "Nur das traute, hochheilige Paar", explanation: "Dieselbe Wendung zweimal: von A hinauf zum C und zurück.", right: "A4:1 A4:0.5 C5:0.75 B4:0.25 A4:0.5 | G4:0.75 A4:0.25 G4:0.5 E4:1.5 | A4:1 A4:0.5 C5:0.75 B4:0.25 A4:0.5 | G4:0.75 A4:0.25 G4:0.5 E4:1.5", left: "F2:1.5 F2:1.5 | C3:1.5 C3:1.5 | F2:1.5 F2:1.5 | C3:1.5 C3:1.5" },
 Part { name: "Schlaf in himmlischer Ruh", explanation: "Der Höhepunkt auf dem hohen E, danach der lange Weg hinunter.", right: "D5:1 D5:0.5 F5:0.75 D5:0.25 B4:0.5 | C5:1.5 E5:1.5 | C5:0.5 G4:0.5 E4:0.5 G4:0.75 F4:0.25 D4:0.5 | C4:3", left: "G2:1.5 G2:1.5 | C3:1.5 C3:1.5 | G2:1.5 G2:1.5 | C3:3" },
 ],
 ..LESSON
 }),
    (Category::Christmas, Lesson {
 title: "O Tannenbaum",
 intro: "In {F major} mit einem {Bb}. Der punktierte Rhythmus klingt feierlich.",
 bpm: 88.0,
 meter: Meter::THREE_FOUR,
 fifths: -1,
 parts: &[
 Part { name: "O Tannenbaum", explanation: "Auftakt auf C. Erst C nach F, dann weiter hinauf zum A.", right: "-:2.5 C4:0.5 | F4:0.75 F4:0.25 F4:1.5 G4:0.5 | A4:0.75 A4:0.25 A4:1.5 A4:0.5 | G4:0.5 A4:0.5 Bb4 E4 | G4 F4 -:0.5 C4:0.5", ..PART },
 Part { name: "Wie treu sind deine Blätter", explanation: "Wörtliche Wiederholung, am Ende der Auftakt zum hohen C.", right: "F4:0.75 F4:0.25 F4:1.5 G4:0.5 | A4:0.75 A4:0.25 A4:1.5 A4:0.5 | G4:0.5 A4:0.5 Bb4 E4 | G4 F4 -:0.5 C5:0.5", ..PART },
 Part { name: "Du grünst nicht nur", explanation: "Die Figur wandert dreimal stufenweise abwärts.", right: "C5:0.5 A4:0.5 D5:1.5 C5:0.5 | C5:0.5 Bb4:0.5 Bb4:1.5 Bb4:0.5 | Bb4:0.5 G4:0.5 C5:1.5 Bb4:0.5 | Bb4:0.5 A4:0.5 A4 -:0.5 C4:0.5", ..PART },
 Part { name: "Schluss", explanation: "Noch einmal der Anfang.", right: "F4:0.75 F4:0.25 F4:1.5 G4:0.5 | A4:0.75 A4:0.25 A4:1.5 A4:0.5 | G4:0.5 A4:0.5 Bb4 E4 | G4 F4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::Christmas, Lesson {
 title: "We Wish You a Merry Christmas",
 intro: "Schwungvolles Lied im Dreivierteltakt. Jede Zeile wiederholt die Figur einen Ton höher.",
 bpm: 130.0,
 meter: Meter::THREE_FOUR,
 groove: Groove::Waltz,
 parts: &[
 Part { name: "We wish you", explanation: "Ein Viertel, vier Achtel, drei Viertel: Dieses Muster kehrt dreimal wieder.", right: "-:2 G4 | C5 C5:0.5 D5:0.5 C5:0.5 B4:0.5 | A4 A4 A4 | D5 D5:0.5 E5:0.5 D5:0.5 C5:0.5 | B4 G4 G4", ..PART },
 Part { name: "And a happy new year", explanation: "Der höchste Ton ist F, danach geht es zum C.", right: "E5 E5:0.5 F5:0.5 E5:0.5 D5:0.5 | C5 A4 G4:0.5 G4:0.5 | A4 D5 B4 | C5:2 G4", ..PART },
 Part { name: "Good tidings we bring", explanation: "Jetzt ruhige Viertel. Genieß den Kontrast.", right: "C5 C5 C5 | B4:2 B4 | C5 B4 A4 | G4:2 -", ..PART },
 ],
 ..LESSON
 }),
    (Category::Christmas, Lesson {
 title: "Joy to the World",
 intro: "Der Anfang ist einfach eine komplette {C major}-Tonleiter abwärts, nur der Rhythmus macht daraus ein Lied.",
 bpm: 92.0,
 meter: Meter::TWO_FOUR,
 parts: &[
 Part { name: "Joy to the world", explanation: "Die Tonleiter von C bis C hinunter.", right: "C5:1 B4:0.75 A4:0.25 | G4:1.5 F4:0.5 | E4:1 D4:1 | C4:1.5 G4:0.5", ..PART },
 Part { name: "Let earth receive", explanation: "Und wieder Schritt für Schritt hinauf.", right: "A4:1.5 A4:0.5 | B4:1.5 B4:0.5 | C5:1.5 C5:0.5", ..PART },
 Part { name: "Let every heart", explanation: "Zweimal dieselbe fallende Figur.", right: "C5:0.5 B4:0.5 A4:0.5 G4:0.5 | G4:0.75 F4:0.25 E4:0.5 C5:0.5 | C5:0.5 B4:0.5 A4:0.5 G4:0.5 | G4:0.75 F4:0.25 E4:0.5 E4:0.5", ..PART },
 Part { name: "And heaven and nature sing", explanation: "Tonwiederholungen mit kleinen Sechzehntelläufen.", right: "E4:0.5 E4:0.5 E4:0.5 E4:0.25 F4:0.25 | G4:1.5 F4:0.25 E4:0.25 | D4:0.5 D4:0.5 D4:0.5 D4:0.25 E4:0.25 | F4:1.5 E4:0.25 D4:0.25", ..PART },
 Part { name: "Schluss", explanation: "Der Oktavsprung von C nach C ist der Höhepunkt.", right: "C4:0.5 C5:1 A4:0.5 | G4:0.75 F4:0.25 E4:0.5 F4:0.5 | E4:1 D4:1 | C4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::Classical,
    Lesson {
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
                ..PART
            },
            Part {
                name: "Teil A, anderer Schluss",
                explanation: "Wie zuvor, aber der letzte Takt beginnt auf D und endet auf C. \
                              Dadurch klingt die Zeile abgeschlossen.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | D4:1.5:2 C4:0.5:1 C4:2:1",
                ..PART
            },
            Part {
                name: "Teil B",
                explanation: "Der Mittelteil pendelt zwischen D, E und C und enthält Achtel. Am \
                              Ende greift der Daumen zum tiefen G.",
                right: "D4:1:2 D4:1:2 E4:1:3 C4:1:1 | D4:1:2 E4:0.5:3 F4:0.5:4 E4:1:3 C4:1:1 | \
                        D4:1:2 E4:0.5:3 F4:0.5:4 E4:1:3 D4:1:2 | C4:1:1 D4:1:2 G3:2:1",
                ..PART
            },
            Part {
                name: "Schluss",
                explanation: "Der zweite A-Teil kommt unverändert zurück.",
                right: "E4:1:3 E4:1:3 F4:1:4 G4:1:5 | G4:1:5 F4:1:4 E4:1:3 D4:1:2 | \
                        C4:1:1 C4:1:1 D4:1:2 E4:1:3 | D4:1.5:2 C4:0.5:1 C4:2:1",
                ..PART
            },
        ],
        ..LESSON
    }),
    (Category::Classical,
    Lesson {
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
        ..LESSON
    }),
    (Category::Classical, Lesson {
 title: "Für Elise (Anfang)",
 intro: "Beethovens berühmtes Albumblatt in {A minor}. Die Hände spielen selten gleichzeitig, sie reichen sich die Töne weiter.",
 bpm: 50.0,
 meter: Meter::THREE_EIGHT,
 parts: &[
 Part { name: "Das Thema", explanation: "Der Wechsel von E und {D#} ist das Markenzeichen. Links und rechts ergänzen sich zu einer durchgehenden Linie.", right: "-:1 E5:0.25 D#5:0.25 | E5:0.25 D#5:0.25 E5:0.25 B4:0.25 D5:0.25 C5:0.25 | A4:0.5 -:0.25 C4:0.25 E4:0.25 A4:0.25 | B4:0.5 -:0.25 E4:0.25 G#4:0.25 B4:0.25 | C5:0.5 -:0.25 E4:0.25 E5:0.25 D#5:0.25", left: "-:1.5 | -:1.5 | A2:0.25 E3:0.25 A3:0.25 -:0.75 | E2:0.25 E3:0.25 G#3:0.25 -:0.75 | A2:0.25 E3:0.25 A3:0.25 -:0.75" },
 Part { name: "Abschluss des Themas", explanation: "Gleicher Beginn, aber am Ende geht es über C und {B} zum A.", right: "E5:0.25 D#5:0.25 E5:0.25 B4:0.25 D5:0.25 C5:0.25 | A4:0.5 -:0.25 C4:0.25 E4:0.25 A4:0.25 | B4:0.5 -:0.25 E4:0.25 C5:0.25 B4:0.25 | A4:1.5", left: "-:1.5 | A2:0.25 E3:0.25 A3:0.25 -:0.75 | E2:0.25 E3:0.25 G#3:0.25 -:0.75 | A2:0.25 E3:0.25 A3:1" },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "Menuett in {G major} (Petzold)",
 intro: "Aus dem Notenbüchlein für Anna Magdalena Bach, lange Johann Sebastian Bach zugeschrieben. Ein höfischer Tanz. Die linke Hand ist vereinfacht.",
 bpm: 110.0,
 meter: Meter::THREE_FOUR,
 fifths: 1,
 parts: &[
 Part { name: "Takte 1 bis 4", explanation: "Das Motiv: langes D, Lauf hinauf, zwei Tonwiederholungen.", right: "D5 G4:0.5 A4:0.5 B4:0.5 C5:0.5 | D5 G4 G4 | E5 C5:0.5 D5:0.5 E5:0.5 F#5:0.5 | G5 G4 G4", left: "G3:2 A3 | B3:3 | C4:3 | B3:3" },
 Part { name: "Takte 5 bis 8", explanation: "Die Linie sinkt in Achteln und bleibt auf A offen.", right: "C5 D5:0.5 C5:0.5 B4:0.5 A4:0.5 | B4 C5:0.5 B4:0.5 A4:0.5 G4:0.5 | F#4 G4:0.5 A4:0.5 B4:0.5 G4:0.5 | A4:3", left: "A3:3 | G3:3 | D4 B3 G3 | D3:3" },
 Part { name: "Takte 9 bis 12", explanation: "Wiederholung des Anfangs.", right: "D5 G4:0.5 A4:0.5 B4:0.5 C5:0.5 | D5 G4 G4 | E5 C5:0.5 D5:0.5 E5:0.5 F#5:0.5 | G5 G4 G4", left: "B3:2 A3 | G3 B3 G3 | C4:3 | B3:3" },
 Part { name: "Takte 13 bis 16", explanation: "Jetzt schließt die Linie auf dem Grundton G.", right: "C5 D5:0.5 C5:0.5 B4:0.5 A4:0.5 | B4 C5:0.5 B4:0.5 A4:0.5 G4:0.5 | A4 B4:0.5 A4:0.5 G4:0.5 F#4:0.5 | G4:3", left: "A3:2 F#3 | G3:2 B3 | C4 D4 D3 | G3:3" },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "Kanon in D (Pachelbel)",
 intro: "Acht Basstöne wiederholen sich das ganze Stück lang. {D major} hat zwei Kreuze: {F#} und {C#}.",
 bpm: 60.0,
 fifths: 2,
 parts: &[
 Part { name: "Die Akkordfolge", explanation: "D, A, {B minor}, {F# minor}, G, D, G, A: Diese Folge steckt in vielen Popsongs.", right: "F#4+A4:2 E4+A4:2 | D4+F#4:2 C#4+F#4:2 | B3+D4:2 A3+D4:2 | B3+D4:2 C#4+E4:2", left: "D3:2 A2:2 | B2:2 F#2:2 | G2:2 D2:2 | G2:2 A2:2" },
 Part { name: "Die Melodie", explanation: "Ruhige halbe Noten, meist in Schritten abwärts.", right: "F#5:2 E5:2 | D5:2 C#5:2 | B4:2 A4:2 | B4:2 C#5:2", left: "D3:2 A2:2 | B2:2 F#2:2 | G2:2 D2:2 | G2:2 A2:2" },
 Part { name: "Viertelbewegung", explanation: "Zwischen die Haupttöne treten Akkordtöne.", right: "D5 F#5 A5 G5 | F#5 D5 F#5 E5 | D5 B4 D5 A4 | G4 B4 A4 C#5", left: "D3:2 A2:2 | B2:2 F#2:2 | G2:2 D2:2 | G2:2 A2:2" },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "Eine kleine Nachtmusik (Anfang)",
 intro: "Mozarts Serenade beginnt mit einem Weckruf aus den Tönen des {G major}-Dreiklangs.",
 bpm: 120.0,
 fifths: 1,
 parts: &[
 Part { name: "Der Ruf", explanation: "Nach jedem langen Ton kommt eine Achtelpause. Zähl sie genau aus.", right: "G4 -:0.5 D4:0.5 G4 -:0.5 D4:0.5 | G4:0.5 D4:0.5 G4:0.5 B4:0.5 D5:2", ..PART },
 Part { name: "Die Antwort", explanation: "Gleicher Rhythmus, jetzt abwärts über {D7}.", right: "C5 -:0.5 A4:0.5 C5 -:0.5 A4:0.5 | C5:0.5 A4:0.5 F#4:0.5 A4:0.5 D4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "Can-Can (Offenbach)",
 intro: "Aus \"Orpheus in der Unterwelt\". Beginn langsam, das Original ist sehr schnell.",
 bpm: 110.0,
 parts: &[
 Part { name: "Erster Teil", explanation: "Kleine Wellen aus Achteln, dazwischen zwei feste Viertel.", right: "C4:4 | D4:0.5 F4:0.5 E4:0.5 D4:0.5 G4 G4 | G4:0.5 A4:0.5 E4:0.5 F4:0.5 D4 D4 | D4:0.5 F4:0.5 E4:0.5 D4:0.5 C4:0.5 C5:0.5 B4:0.5 A4:0.5", ..PART },
 Part { name: "Lauf und Schluss", explanation: "Eine Tonleiter abwärts führt zurück zum C.", right: "G4:0.5 F4:0.5 E4:0.5 D4:0.5 C4:2 | D4:0.5 F4:0.5 E4:0.5 D4:0.5 G4 G4 | G4:0.5 A4:0.5 E4:0.5 F4:0.5 D4 D4 | D4:0.5 F4:0.5 E4:0.5 D4:0.5 C4:2", ..PART },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "Schwanensee (Tschaikowsky)",
 intro: "Das Hauptthema des Balletts, hier in {A minor}. Lange Töne gut aussingen.",
 bpm: 84.0,
 parts: &[
 Part { name: "Das Thema", explanation: "Langes E, dann steigt die Linie von A wieder dorthin.", right: "E5:2 A4:0.5 B4:0.5 C5:0.5 D5:0.5 | E5:1.5 C5:0.5 E5:1.5 C5:0.5 | E5:1.5 A4:0.5 C5:0.5 A4:0.5 F4:0.5 C5:0.5 | A4:4", left: "A2:4 | A2:4 | F2:4 | A2:4" },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "Morgenstimmung (Grieg)",
 intro: "Aus der \"Peer Gynt\"-Suite, hier in {C major}. Die Melodie ist pentatonisch und malt den Sonnenaufgang.",
 bpm: 66.0,
 meter: Meter::SIX_EIGHT,
 parts: &[
 Part { name: "Sonnenaufgang", explanation: "Hinunter und wieder hinauf wie eine ruhige Welle.", right: "G5:0.5 E5:0.5 D5:0.5 C5:0.5 D5:0.5 E5:0.5 | G5:0.5 E5:0.5 D5:0.5 C5:0.5 D5:0.25 E5:0.25 D5:0.25 E5:0.25 | G5:0.5 E5:0.5 G5:0.5 A5:0.5 E5:0.5 A5:0.5 | G5:0.5 E5:0.5 D5:0.5 C5:1.5", left: "C3:3 | C3:3 | A2:3 | C3:3" },
 ],
 ..LESSON
 }),
    (Category::Classical, Lesson {
 title: "The Entertainer (Joplin, Anfang)",
 intro: "Ragtime von 1902. Links läuft der Takt stur durch, rechts tanzt die Melodie dagegen an. Joplin wollte ihn ausdrücklich nicht schnell.",
 bpm: 60.0,
 meter: Meter::TWO_FOUR,
 parts: &[
 Part { name: "Das Thema", explanation: "Auftakt D, {D#}, E. Das hohe C kommt immer knapp neben dem Schlag.", right: "-:1.5 D4:0.25 D#4:0.25 | E4:0.25 C5:0.5 E4:0.25 C5:0.5 E4:0.25 C5:0.25 | C5:1.25 C5:0.25 D5:0.25 D#5:0.25 | E5:0.25 C5:0.25 D5:0.25 E5:0.5 B4:0.25 D5:0.5 | C5:2", left: "-:2 | C3:0.5 E3+G3:0.5 G2:0.5 E3+G3:0.5 | C3:0.5 E3+G3:0.5 G2:0.5 E3+G3:0.5 | G2:0.5 D3+F3:0.5 G2:0.5 D3+F3:0.5 | C3:0.5 E3+G3:0.5 C3:1" },
 ],
 ..LESSON
 }),
];
