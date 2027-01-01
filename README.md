# MIDItieren

![Version](https://img.shields.io/badge/version-0.2.0-blue?style=flat)

Eine App um Klavierspielen mit einem MIDI-Keyboard zu üben.

## Funktionen

- **Keyboard per USB-MIDI**: wird automatisch erkannt, auch wenn du es erst später einschaltest.
- **Warten**: Das Stück wartet, bis du die richtige Taste drückst, und sagt dir, was falsch war.
- **Im Takt**: Metronom mit Einzähler. Jeder Ton wird auf Tonhöhe und Timing geprüft.
- **Anhören**: Die App spielt den Abschnitt vor.
- **Lernbereich**: vier Grundlagen-Übungen und fünf Lieder, in Abschnitte zerlegt und erklärt, mit Fingersatz.
- **Eigene Stücke**: `.mid`-Dateien öffnen oder ins Fenster ziehen. Tonart, Hände und Abschnitte werden geschätzt.
- **Freies Spiel**: zeigt Töne, Intervalle und Akkorde, auf Wunsch mit Metronom.

Der Audio-Eingang (Tonerkennung per Mikrofon oder Line-In) ist noch nicht enthalten.

## Voraussetzungen

- Aktuelles stabiles Rust (`rustup` empfohlen, mindestens 1.87)
- Unter Linux zusätzlich `libasound2-dev`

## Setup & Ausführen

```bash
cargo run --release
```

### Casio CDP-S360 anschließen

USB-Kabel von der Buchse USB Typ B am Piano zum PC, Piano einschalten. Die App verbindet sich von selbst.

### Ohne Keyboard ausprobieren

Die Tasten `A S D F G H J K` spielen C4 bis C5, die Reihe darüber die schwarzen Tasten.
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
| `src/lessons.rs` | Eingebaute Übungen und Lieder |
| `src/music.rs` | Notennamen, Intervalle, Akkorde, Tonart |
| `src/midi_input.rs` | MIDI-Keyboard, liefert `KeyEvent` |
| `src/synth.rs` | Metronom und Vorspielen |
| `src/stage.rs` | Notenbahn, Klaviatur, Taktanzeige |
| `src/app.rs`, `src/app/view.rs` | Anwendungszustand und Oberfläche |
