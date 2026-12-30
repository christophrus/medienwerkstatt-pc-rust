# Technischer Aufbau

Windows-Programm in Rust. Die Oberfläche ist mit [Leptos](https://leptos.dev) geschrieben, wird zu WebAssembly übersetzt und läuft in einem Fenster von [Tauri](https://tauri.app) (Microsoft Edge WebView2). Alles steckt in einer einzigen `.exe`: keine Installation, keine Netzwerkanfragen. Einziges JavaScript ist der Lader `start.js` (zwei Zeilen) und die von `wasm-bindgen` erzeugte Brücke.

## Ordner und Zuständigkeiten

| Ordner | Inhalt |
|---|---|
| `crates/kern/` | **Gemeinsamer Kern** ohne Oberfläche: Typen, Zustand und virtuelles Dateisystem (`store.rs`), Bedingungen, Abwege, Lernweg, Profile. Lektionen und Stationen als JSON in `daten/`. |
| `crates/oberflaeche/src/desktop/` | Simulierter Windows-11-Desktop |
| `crates/oberflaeche/src/buehnen/` | Übungen für Quest 0–2 (Maus und Tastatur) |
| `crates/oberflaeche/src/tutor/`, `src/profile/`, `src/app.rs` | Lektions-Ablauf, Ilona und Klaus, Sprachausgabe, Profile, Wechsel der Ansichten |
| `crates/oberflaeche/statisch/` | `index.html`, CSS, Bilder und Aufnahmen; wandern unverändert ins Programm |
| `crates/app/` | Die Hülle: Fenster, Vollbild, Datei in „Downloads“ ablegen, neue Versionen von GitHub holen (`update.rs`, `netz.rs`) |
| `crates/werkzeuge/` | `cargo werkzeug …` (bauen, vorschau, vertonen, foto-anleitung) und `Sandbox-Pruefung.exe` |

Beim Bauen entsteht zuerst `dist/` (Oberfläche), dann die Hülle, die `dist/` einbettet.

## Zustand (`crates/kern/src/store.rs`)

- Es gibt genau einen Zustand (`State`). Der Kern kennt keine Oberfläche: `mit(|s| …)` liest, freie Funktionen ändern, `beobachte` und `on_event` melden Änderungen und Ereignisse, `abmelden` beendet das.
- In der Oberfläche liest `zustand::waehle(|s| …)` einen Ausschnitt als `Memo`. Neu gezeichnet wird nur, was sich wirklich geändert hat.
- Aktionen: `navigate`, `navigate_up`, `open_explorer`, `close_explorer`, `select`, `select_many`, `verschiebe`, `create_folder`, `create_text_file`, `start_rename`, `cancel_rename`, `rename`, `copy`, `cut`, `paste`, `remove` (→ Papierkorb), `restore`, `purge`, `open` (Doppelklick), Fenster/Startmenü: `open_program`, `close_program`, `minimize_window`, `toggle_maximize`, `activate_window`, `taskbar_click`, `set_window_rect`, `window_moved`, `open_startmenue`, `close_startmenue`, `toggle_startmenue`, dazu `set_doppelklick_ms`, `load_lesson`, `load_default_fs`.
- Hilfen am `State`: `children_of`, `path_of`, `find_by_path`, `programm_ist_offen(name)`, `aktives_fenster()`.
- Fenster-Zustand: `state.fenster[Programmname]` (`minimiert`, `maximiert`, optional ein Rechteck), `state.fenster_stapel` (zuletzt = oben), `state.startmenue`. `state.explorer.open` ist gleich „`fenster` enthält Explorer“. Programmnamen: `Explorer`, `Editor`, `Fotos`.
- Die Aktionen melden ihre Ereignisse selbst. **Der Desktop meldet nur diese zusätzlich** (mit `emit`):
  - `kontextmenue_geoeffnet` mit Ziel `hintergrund` (freie Fläche im Explorer), `element` samt Name (Datei oder Ordner) oder `desktop`
  - `untermenue_geoeffnet` mit Name `neu`: Untermenü „Neu“ geht auf
  - `menue_geschlossen`: Kontextmenü schließt ohne Auswahl
  - `gezeigt` (siehe unten)
- Doppelklicks erkennt die Oberfläche selbst (`helfer::Klicks`), damit das Zeitfenster `settings.doppelklick_ms` einstellbar ist.

## Regeln für die Oberfläche

- `helfer::frisch(schluessel, bau)` baut einen Teil ganz neu auf, wenn sich der Schlüssel ändert (wie `key` in React).
- Zeitgeber über `wecker()`, Ereignis-Hörer über `lausche_hier()`: Beide enden mit der Komponente.
- Signale einer abgebauten Komponente zu lesen, bricht das Programm ab. Wo ein Handler später noch laufen kann, `try_…` benutzen.
- Alles, was vom Fenster abhängt (Vollbild, Dateien), steht in `plattform.rs`, dort auch die Ersatzwege für die Vorschau im Browser.

## data-tutor-Vertrag

Der Tutor findet Elemente über `document.querySelector('[data-tutor="…"]')`, um sie hervorzuheben oder mit der Hand darauf zu zeigen. Der Desktop setzt diese Attribute:

| data-tutor | Element |
|---|---|
| `hintergrund` | freie Fläche im Inhaltsbereich des Explorers |
| `element:<Name>` | Datei/Ordner im Inhaltsbereich, z. B. `element:Sommerfest.jpg`; `element:neu` ist der zuletzt angelegte Ordner, egal wie er inzwischen heißt |
| `umbenennen-feld` | Eingabefeld beim Umbenennen |
| `menue:ausschneiden`, `menue:kopieren`, `menue:umbenennen`, `menue:loeschen` | Symbole oben im Kontextmenü einer Datei |
| `menue:oeffnen` | „Öffnen“ im Kontextmenü einer Datei |
| `menue:neu`, `menue:neu-ordner`, `menue:neu-textdokument`, `menue:einfuegen` | Kontextmenü des Hintergrunds |
| `menue:wiederherstellen`, `menue:endgueltig-loeschen` | Kontextmenü im Papierkorb |
| `seitenleiste:<Name>` | Einträge links im Explorer: Desktop, Dokumente, Bilder, Musik, Papierkorb |
| `desktop:Explorer`, `desktop:Papierkorb` | Symbole auf dem Desktop |
| `taskleiste:<Programm>` | Symbol in der Taskleiste: `taskleiste:Explorer`, `taskleiste:Editor`, `taskleiste:Fotos` (`taskleiste:explorer` bleibt als Alias) |
| `taskleiste`, `startknopf`, `uhr` | Taskleiste (ganze Leiste), Startknopf, Uhr |
| `hintergrundbild` | freie Desktop-Fläche hinter Symbolen und Fenstern |
| `startmenue`, `startmenue:Explorer`, `startmenue:Editor`, `startmenue:Fotos`, `startmenue:einaus` | Startmenü, seine Kacheln, Ein/Aus-Knopf |
| `fenster:<Programm>`, `titelleiste:<Programm>` | Fenster bzw. Titelleiste (zum Verschieben) |
| `fenster-minimieren:<Programm>`, `fenster-maximieren:<Programm>`, `fenster-schliessen:<Programm>` | Knöpfe oben rechts (`explorer-schliessen` bleibt als Alias für den Explorer) |
| `editor-textfeld`, `fotos-galerie`, `foto:<Titel>` | Inhalt von Editor und Fotos |
| `explorer-zurueck`, `explorer-hoch` | Navigationsknöpfe |
| `editor-menue:datei`, `menue:speichern`, `menue:speichern-unter` | Datei-Menü des Editors |
| `rueckfrage:speichern`, `rueckfrage:nicht-speichern`, `rueckfrage:abbrechen` | Rückfrage „Möchtest du die Änderungen speichern?“ |
| `speichern-fenster`, `speichern-seitenleiste:<Name>`, `speichern-ordner:<Name>`, `speichern-hoch`, `speichern-adresse`, `speichern-name-leer` / `speichern-name` (leer / ausgefüllt), `speichern-ok`, `speichern-abbrechen` | Fenster „Speichern unter“ |
| `explorer-seitenleiste`, `explorer-adresse`, `explorer-status` | Teile des Explorers (melden `gezeigt` mit demselben Namen; der Inhaltsbereich `hintergrund` meldet `gezeigt` als `explorer-inhalt`) |

## Lektionen

Format siehe `Lektion` in `crates/kern/src/typen.rs`; die Lektionen selbst stehen in `crates/kern/daten/lektionen.json` (Stationen: `quests.json`). Ein Schritt ist geschafft, wenn `bedingungen::erfuellt(&schritt.bis, state, ereignis)` wahr ist. Nach jedem Ereignis wird außerdem `lektion.ziel` geprüft: Ist das Ziel schon erreicht, ist die Lektion fertig (auch wenn Schritte übersprungen wurden).

**Freischalten:** Funktionen, die noch keine Lektion erklärt hat, stehen ausgegraut im Menü (Typ `Funktion` in `typen.rs`, derzeit `endgueltig-loeschen` und `speicher-rueckfrage`; ohne letztere schließt der Editor ohne Rückfrage). Eine Lektion schaltet sie mit `"freigeschaltet": ["endgueltig-loeschen"]` unter `start` frei; der Store hält das in `state.freigeschaltet`.

**Abweg:** In welchem Ordner ein Schritt spielt, ergibt sich aus der Lektion (`heim_ort` in `crates/kern/src/abweg.rs`: letzter früherer Schritt mit `ort`, sonst `start.ort`). Ist der Explorer woanders, minimiert oder zu, zeigt das Panel „Hoppla!“ mit dem Rückweg und `Hinweis` zeigt mit der Hand darauf. Ausgenommen sind Schritte, deren `bis` eine `ort`-Bedingung enthält, Schritte mit `ortEgal: true` und Schritte, bevor die Lektion den Explorer geöffnet hat.

**Ist noch alles da?** `crates/kern/src/fehlt.rs` prüft das für alle Desktop-Lektionen gemeinsam. Eine Lektion gibt nur an, was sie braucht:
- `Lektion.bleibt: ['Bilder/Ausstellung', …]`: Dateien und Ordner, die nicht gelöscht, umbenannt oder verschoben sein dürfen (äußere Ordner zuerst). Welche gemeint sind, bleibt über `FsNode::herkunft` (Pfad beim Start) erkennbar.
- `Schritt.ablage: 'Bilder/Sommerfest.jpg'`: muss kopiert (nicht ausgeschnitten) in der Zwischenablage liegen.
- `Schritt.fenster` / `Schritt.sichtbar: ['Editor']`: Programme müssen offen bzw. offen und zu sehen sein.

Fehlt etwas, nennt das „Hoppla!“ immer nur den nächsten Handgriff. Beim Anlegen eines Ordners (`{ neuerOrdner }`, `{ existiert, typ: 'folder' }`) wird ohne weitere Angaben geprüft.

**Bedingungen:** Wo es geht, Zustände statt Ereignisse nehmen (`{ programmOffen }`, `{ fenster, zustand }`, `{ inAblage }`, `{ neuerOrdner }`, `{ existiert }`). Ereignisse aus der kurzen „Gut gemacht!“-Pause gehen sonst verloren. Den Zählerstand der Übungen (`fortschritt`) merkt sich `Ablauf` in `tutor/lektion.rs`. Ein `ziel` beendet die Lektion sofort, deshalb nur setzen, wenn es nicht aus Versehen erreichbar ist.

Für Schritte, die den Editor brauchen, prüft `crates/kern/src/abweg.rs` zusätzlich: Editor zu, Fenster „Speichern unter“ zu oder am falschen Ort, Datei im falschen Ordner gespeichert, nichts mehr zu speichern. Der Zielordner kommt aus `bis` (`{ speichernOrt }` oder `{ ereignis: 'gespeichert', ort }`). Beim Schritt mit `{ editorGespeichertUndZu: true }` führen alle Umwege (auch „Nicht speichern“, `state.verworfen`) zurück zum X und zur Rückfrage, damit der Editor danach sicher zu ist. Beim Umbenennen (`{ wirdUmbenannt }`, `{ umbenannt, zu }`) fängt dieselbe Datei ab: vertippt, Namensfeld zu, anderes Foto erwischt, Foto gelöscht. Welche Datei gemeint ist, bleibt über `FsNode::urname` auch nach dem Umbenennen erkennbar. `{ eines: [...] }` ist erfüllt, sobald eine der Bedingungen zutrifft.

**Ziehen und Markieren** (`desktop/ziehen.rs`): Elemente lassen sich auf alles ziehen, was `data-ablage=<Ordner-Id>` trägt (Ordner, Seitenleiste, Papierkorb). Ziehen verschiebt immer. Ein Rahmen ab einer weißen Stelle markiert mehrere Elemente (`state.selected_ids`), Menü und Entf-Taste gelten dann für alle. Gezogen wird erst ab 10 px Bewegung, und wer auf dem Element selbst loslässt, hat nur geklickt. Bedingungen: `{ allesMarkiert: Ordner }`, `{ verschoben: [Startpfade], nach: Ordner }`. `state.zug_daneben` merkt sich, dass zuletzt neben einem Ordner losgelassen wurde (für das „Hoppla!“).

**Vorlesen** (`tutor/sprache.rs`): `sprich()` spielt eine Aufnahme aus `crates/oberflaeche/statisch/stimmen/` ab, wenn es für Figur und Text eine gibt (`crates/kern/daten/aufnahmen.json`), sonst spricht die Computerstimme von Windows. Welche Texte eine Station braucht, sammelt `crates/kern/src/sprechtexte.rs`; neue gesprochene Textarten dort ergänzen. Der Name aus `{name}` kommt in Aufnahmen nicht vor.

## Fenster, Startmenü und gemeldete Ereignisse (Quest 3)

Fenster (Explorer, Editor, Fotos) laufen über den Rahmen in `desktop/rahmen.rs`: Minimieren, Maximieren/Wiederherstellen, Schließen, Verschieben an der Titelleiste (im Desktop-Bereich gehalten), Stapelreihenfolge per Klick. Die Taskleiste verhält sich wie in Windows: minimiert → zurückholen, offen aber nicht aktiv → nach vorn, aktiv → minimieren.

Ereignisse (name = Programmname):
- `startmenue_geoeffnet` / `startmenue_geschlossen`
- `programm_geoeffnet` (nur beim Neuöffnen) / `programm_geschlossen`; der Explorer meldet zusätzlich weiter `explorer_geoeffnet` / `explorer_geschlossen`
- `fenster_minimiert`, `fenster_maximiert`, `fenster_wiederhergestellt` (aus Minimiert oder aus Maximiert), `fenster_aktiviert` (nach vorn geholt; beim Zurückholen aus Minimiert kommt erst `wiederhergestellt`, dann `aktiviert`)
- `fenster_verschoben`: erst beim Loslassen und nur bei mindestens 8 px Bewegung
- `gezeigt` (einmal pro Betreten): `startknopf`, `taskleiste`, `uhr`, `desktop-symbol` (Explorer- oder Papierkorb-Symbol), `papierkorb`, `hintergrundbild`
- Speichern (Editor): `editor_menue_geoeffnet`, `speichern_dialog_geoeffnet`, `speichern_ort` (ort = Pfad des gewählten Ordners), `gespeichert` (name, ort), `speichern_abgebrochen`, `rueckfrage_geoeffnet`. Bedingungen können mit `{ ereignis, ort }` auf den Ordner prüfen. Der Editor-Text liegt im Store (`state.editor`), „Speichern unter“ in `state.speichern`; Schließen des Editors leert ihn. Dateien mit `inhalt` (Lektion: `start.inhalte`) öffnet ein Doppelklick im Editor; Dateien ohne Inhalt melden nur `geoeffnet`. Weicht `editor.text` von `editor.gespeichert` ab, steht ein `*` im Titel.
- `text` aus dem Editor: erst wenn mit Enter abgeschlossen wird und seit dem letzten Speichern mindestens 2 neue Wörter dastehen (`text_fertig`); Speichern zählt wie Enter
