# MIDItieren

![Version](https://img.shields.io/badge/version-0.10.0-blue?style=flat)

Eine App um Klavierspielen mit einem MIDI-Keyboard zu üben.

## Funktionen

- **Keyboard per USB-MIDI**: wird automatisch erkannt, auch wenn du es erst später einschaltest. Das Haltepedal wird mit aufgenommen.
- **Drei Übungsarten**: *Anhören*, *Warten* (das Stück wartet auf die richtige Taste) und *Im Takt* (Metronom oder Schlagzeug, Töne und Timing werden bewertet).
- **41 Lektionen**: Grundlagen, Noten lesen, Takt und Rhythmus (2/4 bis 12/8, Triolen, Synkopen, Swing) und Musikrichtungen von Blues bis Bossa Nova.
- **34 Lieder**: Kinderlieder, Traditionelles, Weihnachten, Klassik und Ragtime, in Abschnitten erklärt und mit Fingersatz.
- **Tonleitern**: 14 Arten auf allen zwölf Grundtönen, mit einer oder beiden Händen, auch in Terzen oder Dreiergruppen.
- **Noten lesen**: Trainer mit sechs Stufen für Violin- und Bassschlüssel. Alle Stücke lassen sich als Notenblatt anzeigen.
- **Metronom**: neun Taktarten, fünf Unterteilungen, 16 Rhythmen, stille Takte, schrittweise Temposteigerung, Tempo tippen.
- **Aufnahme**: speichern als MIDI oder WAV, anhören oder direkt als Übung öffnen.
- **Taktanalyse**: *Mitschneiden* nimmt Durchgänge mit Metronom oder im Modus *Im Takt* auf. Danach siehst du, wie viele Töne genau auf dem Schlag lagen, zu früh, zu spät, falsch oder ausgelassen waren.
- **Eigene MIDI-Sammlung**: ganze Ordner hinzufügen, Unterordner werden zu aufklappbaren Genre-Gruppen. Die Suche findet Titel und Ordner. Bei Dateien mit vielen Instrumenten wählst du aus, welche Stimmen du spielst.
- **Verlauf**: Taktanalysen bleiben gespeichert. Ein Diagramm zeigt je Übung, wie sich der Anteil der Töne im Takt entwickelt.
- **Takt- und Tempowechsel** in MIDI-Dateien gelten beim Üben, in der Anzeige und im PDF.
- **Transponieren**: jedes Lied um bis zu eine Oktave höher oder tiefer, schwarze Tasten wahlweise mit Kreuzen oder Be. Das gilt auch für den PDF-Export.
- **Notenblätter zum Drucken**: *Als PDF* speichert jedes Stück als A4-Notenblatt, auf Wunsch mit Notennamen und Fingersatz. Das geht auch mit importierten MIDI-Dateien. Der Export braucht Windows.
- **Zehn Klänge** und umschaltbare Notennamen (deutsch oder englisch).

Der Audio-Eingang (Tonerkennung per Mikrofon oder Line-In) ist noch nicht enthalten.

## Herunterladen (Windows)

Die fertige `MIDItieren.exe` liegt unter [Releases](https://github.com/TGBox/MIDItieren/releases/latest). Herunterladen und starten, eine Installation ist nicht nötig.

Die Datei ist nicht signiert. Meldet sich Windows SmartScreen, auf *Weitere Informationen* und dann *Trotzdem ausführen* klicken.

## Voraussetzungen

- Aktuelles stabiles Rust (`rustup` empfohlen, mindestens 1.88)
- Unter Linux zusätzlich `libasound2-dev`

## Setup & Ausführen

```bash
cargo run --release
```

### Casio CDP-S360 anschließen

USB-Kabel von der Buchse USB Typ B am Piano zum PC, Piano einschalten. Die App verbindet sich von selbst.

### Ohne Keyboard ausprobieren

Die Tasten `A S D F G H J K L Ö Ä` spielen C4 bis F5, die Reihe darüber die schwarzen Tasten.
Enthält eine Übung andere Töne und ist kein MIDI-Keyboard verbunden, weist die App darauf hin.
Die Leertaste startet und stoppt.

## Entwicklung

```bash
cargo test
cargo test screenshots -- --ignored   # Bilder der Oberfläche in target/screens
```

Dieses Projekt verwendet **egui / eframe**.

| Datei | Aufgabe |
| --- | --- |
| `src/practice.rs` | Bewertung von Tönen und Timing, ohne Geräte- oder UI-Abhängigkeit |
| `src/song.rs` | Liedmodell, Kurznotation, MIDI-Import |
| `src/library.rs` | Liest Ordner mit MIDI-Dateien ein |
| `src/lessons/` | Eingebaute Lektionen und Lieder |
| `src/scales.rs` | Erzeugt Tonleiter-Übungen |
| `src/reading.rs` | Trainer zum Notenlesen |
| `src/fingering.rs` | Schlägt Fingersätze vor |
| `src/music.rs` | Notennamen, Schreibweise, Intervalle, Akkorde, Tonart |
| `src/rhythm.rs` | Taktarten, Metronom, Rhythmen |
| `src/midi_input.rs` | MIDI-Keyboard, liefert `InputEvent` |
| `src/recording.rs` | Aufnahme, Export als MIDI und WAV |
| `src/analysis.rs`, `src/chart.rs` | Taktanalyse und ihr Diagramm |
| `src/synth.rs` | Klänge und Schlagzeug |
| `src/stage.rs`, `src/sheet.rs` | Notenbahn, Klaviatur, Notenblatt |
| `src/app.rs`, `src/app/` | Anwendungszustand und Oberfläche |

### Neue Lieder eintragen

Lieder stehen in `src/lessons/songs.rs` in einer Kurznotation: `C4` ist eine Viertel, `F#4:0.5:2` eine Achtel
mit Finger 2, `C4+E4+G4:4` ein Akkord, `-` eine Pause und `|` ein Taktstrich. Tonnamen in Texten stehen in
geschweiften Klammern, etwa `{Bb}` oder `{A minor}`, damit die App sie in die gewählte Notation übersetzt.
`cargo test` prüft, ob jeder Takt aufgeht.
