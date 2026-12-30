# PC-Werkstatt (Arbeitstitel)

Lernsoftware für eine Medienwerkstatt, für alle, die in Ruhe den Umgang mit dem PC lernen möchten: Sie üben die elementaren PC-Grundlagen (Maus, Fenster, Ordner & Dateien, Tastatur) spielerisch, in einer geschützten Übungsumgebung, ohne Druck und ohne Sorge, etwas kaputt zu machen. Begleitet werden sie von Ilona und Klaus, den Holzmarionetten der Werkstatt.

- Konzept: [docs/KONZEPT.md](docs/KONZEPT.md)
- Foto-Anleitung für die Figuren: [docs/Foto-Anleitung-Ilona-Klaus.pdf](docs/Foto-Anleitung-Ilona-Klaus.pdf)
- Technischer Aufbau: [docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md)

Dieses Projekt ist die Rust-Fassung der früheren Web-App `medienwerkstatt-pc` (TypeScript und React). Sie läuft als eigenes Windows-Programm.

## Status

Prototyp mit komplettem Lernpfad ab null, verbunden durch die Rahmengeschichte „Die Ausstellung“:
- **Quest 0 „Hallo, Computer!“**: Maus bewegen, zeigen, klicken (läuft ganz ohne Klicken an)
- **Quest 1 „Klaus’ Fundkiste“**: Doppelklick, Rechtsklick, Ziehen, Mausrad
- **Quest 2 „Ein Schild für die Ausstellung“**: Tastatur bis zum eigenen Namen
- **Quest 3 „Unterwegs in Windows“**: Desktop-Tour, Startmenü, Programme, Fenster
- **Quest 4 „Die Fotos kommen an ihren Platz“**: Explorer kennenlernen, Ordner erstellen, Text speichern und ändern, Datei umbenennen, kopieren, mit der Maus verschieben (auch mehrere), löschen und zurückholen

Dazu: Weg-Übersicht mit „Weitermachen“, Überleitungen zwischen den Aufgaben, Ausstellungswand, Lernpass, Ilona und Klaus mit drei Hilfe-Stufen, Profile (alle Texte duzen), Vorlesen (Quest 0 mit Aufnahmen, sonst die Computerstimme von Windows).

## Für die Werkstatt bauen

```powershell
cargo werkzeug bauen
```

Danach liegen im Ordner `ausgabe/`:

- `PC-Werkstatt.exe`: die Lernsoftware. Eine einzige Datei, läuft ohne Installation und ohne Admin-Rechte: auf den Werkstatt-PC kopieren und doppelklicken.
- `Sandbox-Pruefung.exe`: prüft, ob ein PC Windows Sandbox kann (liest nur aus).

Gut zu wissen:

- Das Programm braucht **Microsoft Edge WebView2**. Bei Windows 11 ist es dabei, bei Windows 10 meistens. Fehlt es, erscheint beim Start eine Meldung.
- Die Datei ist **nicht signiert**. Windows SmartScreen oder die IT-Richtlinien können beim ersten Start warnen oder sie sperren. Vorher auf einem Werkstatt-PC ausprobieren.
- Profile und Fortschritt liegen im Windows-Konto unter `%LOCALAPPDATA%\de.medienwerkstatt.pc-werkstatt`.
- **Profile aus der früheren Web-App übernehmen:** dort „Einstellungen“ → „Profil exportieren“, hier auf dem Startbildschirm „Profil importieren“. Das Dateiformat ist gleich geblieben. Genauso kommt ein Profil auf einen anderen PC.

Das Programm startet im **Vollbild**. Esc (neben den Übungen auch „☰ Menü“) öffnet das Menü mit Einstellungen und „PC-Werkstatt beenden“. Das Vollbild lässt sich nur in den Einstellungen abschalten (pro Profil, gilt ab dem Anklicken des Profils).

Startparameter: `--sprachlog` zeigt unten links ein Protokoll der Sprachausgabe (welcher Satz wann angefordert wurde, wann er startete und warum er endete). `--nur-desktop` zeigt nur den Übungs-Desktop. `--ohne-update` schaltet die Suche nach neuen Versionen ab.

## Updates

Programme aus einem **GitHub-Release** suchen bei jedem Start im Hintergrund nach einer neuen Version, laden sie und tauschen ihre eigene Datei aus. Die neue Version gilt ab dem nächsten Start; auf dem Startbildschirm gibt es dafür auch den Knopf „Jetzt neu starten“. Übungen werden nie unterbrochen. Welche Version läuft, steht unten auf dem Startbildschirm.

- Der Ordner mit der `.exe` muss **beschreibbar** sein. Ist er es nicht, steht unten „Neue Version … ließ sich nicht einrichten“, und die Datei muss von Hand ausgetauscht werden.
- Ohne Internet passiert nichts, das Programm läuft normal.
- **Selbst gebaute** Programme (`cargo werkzeug bauen`) suchen nicht. Für die Werkstatt-PCs also die Datei aus dem Release nehmen.
- Releases bis `v0.2.0-2` können das noch nicht und müssen einmal von Hand ersetzt werden.

## Entwickeln

Voraussetzungen: [rustup](https://rustup.rs) und die Visual Studio Build Tools mit „Desktopentwicklung mit C++“ samt Windows SDK. Rust-Version und WebAssembly-Ziel stehen in `rust-toolchain.toml`, rustup holt sie von selbst. Weitere Programme (Node.js, tauri-cli, wasm-bindgen) sind nicht nötig.

```powershell
cargo werkzeug vorschau
```

Dann im Browser http://localhost:5200 öffnen. Dort gehen auch `?nur-desktop` und `?sprachlog`. Nach Änderungen neu starten.

```powershell
cargo test
```

Der Test `original` in `crates/kern` spielt tausende aufgezeichnete Handgriffe nach und vergleicht jeden Zustand mit dem der früheren TypeScript-Fassung.

## Release auf GitHub

Auf GitHub unter „Actions“ → „Release bauen“ → „Run workflow“ starten. Der Lauf testet und baut alles und legt die fertigen Programme unter „Releases“ ab, z. B. als `v0.2.0-2` (Version aus `Cargo.toml` und laufende Nummer). Bei einem Push startet nichts von selbst. **Jedes neue Release kommt beim nächsten Start auf alle Werkstatt-PCs** (über die Datei `update.json` darin). Ein fehlerhaftes Release ersetzt man durch ein neueres; zurück zu einer älteren Version gehen die Programme nicht.

## Vertonen

Ilona und Klaus sprechen mit vorab erzeugten Aufnahmen (bisher Quest 0), sonst mit der Computerstimme von Windows. Stimmen und Einstellungen stehen in `crates/werkzeuge/daten/stimmen.json`, der ElevenLabs-Schlüssel in der Umgebungsvariable `ELEVENLABS_API_KEY` oder in `.env` (nie ins Git).

```powershell
cargo werkzeug vertonen q0
```

```powershell
cargo werkzeug vertonen q0 --los
```

Die erste Zeile zählt nur, die zweite nimmt auf und verbraucht Guthaben. Vorhandene Aufnahmen kosten nichts noch einmal. Wird ein Text geändert, liest ihn die Computerstimme, bis er neu aufgenommen ist.

## Foto-Anleitung

```powershell
cargo werkzeug foto-anleitung
```

Erzeugt `docs/Foto-Anleitung-Ilona-Klaus.pdf` neu. Die Texte stehen in `crates/werkzeuge/src/foto_anleitung.rs`.
