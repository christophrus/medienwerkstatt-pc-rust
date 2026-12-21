//! Gemeinsame Typen für Desktop, Tutor und Profile.
//! Die JSON-Namen entsprechen den Daten in `daten/`.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Folder,
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileIcon {
    Image,
    Text,
    Doc,
    Music,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FsNode {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub typ: NodeType,
    /// Eltern-Ordner; für Dinge im Papierkorb: `root::TRASH`
    pub parent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<FileIcon>,
    /// Nur im Papierkorb: ursprünglicher Eltern-Ordner
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_from: Option<String>,
    /// Textdatei mit Inhalt: Nur solche Dateien öffnet ein Doppelklick im Editor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inhalt: Option<String>,
    /// Name beim Start der Lektion, sobald das Element umbenannt wurde. So bleibt erkennbar, welches es war.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urname: Option<String>,
    /// Pfad beim Start der Lektion. Kopien und neu Angelegtes haben keinen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub herkunft: Option<String>,
}

impl FsNode {
    pub fn ist_ordner(&self) -> bool {
        self.typ == NodeType::Folder
    }
    pub fn liegt_in(&self, ordner: &str) -> bool {
        self.parent_id.as_deref() == Some(ordner)
    }
}

/// Feste Fächer des virtuellen Dateisystems (Kennungen).
pub mod root {
    pub const DESKTOP: &str = "desktop";
    pub const DOKUMENTE: &str = "dokumente";
    pub const BILDER: &str = "bilder";
    pub const MUSIK: &str = "musik";
    pub const TRASH: &str = "trash";

    /// Kennung und angezeigter Name
    pub const ALLE: [(&str, &str); 5] = [
        (DESKTOP, "Desktop"),
        (DOKUMENTE, "Dokumente"),
        (BILDER, "Bilder"),
        (MUSIK, "Musik"),
        (TRASH, "Papierkorb"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AblageArt {
    Copy,
    Cut,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Clipboard {
    pub mode: AblageArt,
    pub ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Zeitfenster für einen Doppelklick in ms
    pub doppelklick_ms: u32,
    /// Beschriftungen unter den Symbolen im Kontextmenü („Stützräder“)
    pub beschriftungen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rechteck {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Zustand eines offenen Fensters.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct FensterZustand {
    pub minimiert: bool,
    pub maximiert: bool,
    /// Eigene Position und Größe in px relativ zum Desktop; `None` = Standardplatz des Programms
    #[serde(flatten)]
    pub rect: Option<Rechteck>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExplorerZustand {
    pub open: bool,
    pub location: String,
}

/// `gespeichert` = Text beim letzten Öffnen/Speichern; weicht `text` davon ab, gibt es ungespeicherte Änderungen.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorZustand {
    pub text: String,
    /// Datei, unter der der Text gespeichert ist (`None` = „Unbenannt“)
    pub datei_id: Option<String>,
    pub gespeichert: String,
}

/// Was der Editor nach der Rückfrage „Änderungen speichern?“ tun soll.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "art", rename_all = "lowercase")]
pub enum Danach {
    Schliessen,
    Oeffnen { id: String },
}

/// Fenster „Speichern unter“: `ort` = Ordner, den es zeigt; `danach` = was nach dem Speichern weitergeht
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SpeichernZustand {
    pub ort: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub danach: Option<Danach>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub nodes: IndexMap<String, FsNode>,
    pub clipboard: Option<Clipboard>,
    /// `open` ist gleich „`fenster` enthält Explorer“
    pub explorer: ExplorerZustand,
    /// Offene Fenster nach Programmname („Explorer“, „Editor“, „Fotos“)
    pub fenster: IndexMap<String, FensterZustand>,
    /// Stapelreihenfolge der offenen Fenster, zuletzt = ganz oben
    pub fenster_stapel: Vec<String>,
    pub startmenue: bool,
    /// Element, das gerade umbenannt wird (Eingabefeld sichtbar)
    pub renaming_id: Option<String>,
    /// Für diese Lektion freigeschaltete Funktionen (alles andere bleibt ausgegraut)
    pub freigeschaltet: Vec<Funktion>,
    pub editor: EditorZustand,
    pub speichern: Option<SpeichernZustand>,
    /// Rückfrage „Änderungen speichern?“ offen? Enthält, was nach der Antwort passieren soll.
    pub rueckfrage: Option<Danach>,
    /// Zuletzt wurden Änderungen mit „Nicht speichern“ verworfen und seitdem nichts Neues gespeichert
    pub verworfen: bool,
    /// Zuletzt neu angelegter Ordner – bleibt Ziel für „Zeig mir, wo“, auch wenn er falsch benannt wurde
    pub neu_id: Option<String>,
    /// Markierte Elemente im Explorer
    pub selected_ids: Vec<String>,
    /// Zuletzt wurde etwas gezogen, aber nicht auf einem Ordner losgelassen
    pub zug_daneben: bool,
    pub settings: Settings,
}

// ---------- Ereignisse ----------

/// Ereignisse, die der Desktop und die Übungen melden und der Tutor auswertet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EreignisTyp {
    KontextmenueGeoeffnet,
    UntermenueGeoeffnet,
    MenueGeschlossen,
    OrdnerErstellt,
    Umbenannt,
    Kopiert,
    Ausgeschnitten,
    Eingefuegt,
    /// Mit der Maus auf einen Ordner gezogen; ziel = Name des Ordners
    Verschoben,
    Geloescht,
    Wiederhergestellt,
    Navigiert,
    Geoeffnet,
    ExplorerGeoeffnet,
    ExplorerGeschlossen,
    // Übungsflächen (Quest 0–2)
    /// Zeiger wurde bewegt (gedrosselt)
    ZeigerBewegt,
    /// Zeiger zeigt auf ein benanntes Ding (Hover-Beginn). Auch für die Windows-Tour.
    Gezeigt,
    Geklickt,
    Doppelgeklickt,
    Rechtsgeklickt,
    Abgelegt,
    Gescrollt,
    Taste,
    /// Aktueller Text in einem Tipp-Spiel oder fertiger Text im Editor
    Text,
    /// Zählerstand eines Spiels. Bedingung `fortschritt: n` prüft wert >= n.
    SpielFortschritt,
    // Windows (Quest 3)
    StartmenueGeoeffnet,
    StartmenueGeschlossen,
    ProgrammGeoeffnet,
    ProgrammGeschlossen,
    FensterMinimiert,
    FensterMaximiert,
    FensterWiederhergestellt,
    FensterAktiviert,
    FensterVerschoben,
    // Editor und Speichern (Quest 4)
    EditorMenueGeoeffnet,
    SpeichernDialogGeoeffnet,
    SpeichernOrt,
    Gespeichert,
    SpeichernAbgebrochen,
    RueckfrageGeoeffnet,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Ereignis {
    #[serde(rename = "type")]
    pub typ: EreignisTyp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ziel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ort: Option<String>,
    /// Umbenannt: der alte Name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Text: der Text; Taste: der Name der Taste
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wert: Option<u32>,
}

impl Ereignis {
    pub fn neu(typ: EreignisTyp) -> Self {
        Self { typ, name: None, ziel: None, ort: None, alt: None, text: None, wert: None }
    }
    pub fn mit_name(typ: EreignisTyp, name: impl Into<String>) -> Self {
        Self::neu(typ).name(name)
    }
    pub fn gezeigt(name: &str) -> Self {
        Self::mit_name(EreignisTyp::Gezeigt, name)
    }
    pub fn fortschritt(wert: usize) -> Self {
        Self { wert: Some(wert as u32), ..Self::neu(EreignisTyp::SpielFortschritt) }
    }
    pub fn text(text: impl Into<String>) -> Self {
        Self { text: Some(text.into()), ..Self::neu(EreignisTyp::Text) }
    }
    pub fn name(mut self, x: impl Into<String>) -> Self {
        self.name = Some(x.into());
        self
    }
    pub fn ziel(mut self, x: impl Into<String>) -> Self {
        self.ziel = Some(x.into());
        self
    }
    pub fn ort(mut self, x: impl Into<String>) -> Self {
        self.ort = Some(x.into());
        self
    }
    pub fn alt(mut self, x: impl Into<String>) -> Self {
        self.alt = Some(x.into());
        self
    }
}

// ---------- Lektionen ----------

/// Feste Rollen: Ilona erklärt, hilft und gibt Tipps. Klaus lernt mit, fragt und freut sich.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sprecher {
    Ilona,
    Klaus,
}

impl Sprecher {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ilona => "Ilona",
            Self::Klaus => "Klaus",
        }
    }
    /// Kennung in Daten und Dateinamen
    pub fn id(self) -> &'static str {
        match self {
            Self::Ilona => "ilona",
            Self::Klaus => "klaus",
        }
    }
}

/// Ein Satz einer Figur. Alle Texte duzen. `{name}` wird durch den Namen ersetzt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Satz {
    pub sprecher: Sprecher,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FensterLage {
    /// ganz vorn
    Aktiv,
    Sichtbar,
    Minimiert,
    Gross,
    /// zu sehen und nicht maximiert
    Normal,
}

/// Wann ist ein Schritt geschafft? Welche Bedingung gemeint ist, erkennt man am ersten Feld.
/// `Ereignis` steht vorn, weil es ebenfalls ein Feld `ort` haben kann.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum Bedingung {
    Ereignis {
        ereignis: EreignisTyp,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ziel: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ort: Option<String>,
    },
    Existiert {
        existiert: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        typ: Option<NodeType>,
    },
    Fehlt { fehlt: String },
    ImPapierkorb { im_papierkorb: String },
    Ort { ort: String },
    /// Das Fenster „Speichern unter“ zeigt gerade diesen Ordner
    SpeichernOrt { speichern_ort: String },
    /// Der Editor ist zu, und es ging nichts verloren
    EditorGespeichertUndZu { editor_gespeichert_und_zu: bool },
    /// Das Namensfeld dieser Datei ist offen, oder sie hat schon einen anderen Namen
    WirdUmbenannt { wird_umbenannt: String },
    /// Die Datei mit diesem ursprünglichen Namen liegt jetzt unter diesem Pfad
    Umbenannt { umbenannt: String, zu: String },
    Fortschritt { fortschritt: u32 },
    /// Programm ist offen (egal ob minimiert)
    ProgrammOffen { programm_offen: String },
    Fenster { fenster: String, zustand: FensterLage },
    /// Diese Datei (Pfad beim Start) wurde kopiert und liegt in der Zwischenablage
    InAblage { in_ablage: String },
    /// In diesem Ordner (Pfad) liegt ein neu angelegter Ordner
    NeuerOrdner { neuer_ordner: String },
    /// Alles, was in diesem Ordner (Pfad) liegt, ist markiert
    AllesMarkiert { alles_markiert: String },
    /// Diese Dateien (Pfade beim Start) liegen jetzt in diesem Ordner, egal auf welchem Weg
    Verschoben { verschoben: Vec<String>, nach: String },
    Alle { alle: Vec<Bedingung> },
    Eines { eines: Vec<Bedingung> },
}

impl Bedingung {
    pub fn ist_ereignis(&self, typ: EreignisTyp) -> bool {
        matches!(self, Self::Ereignis { ereignis, .. } if *ereignis == typ)
    }
}

/// Funktionen, die erst eine Lektion erklären muss, bevor sie benutzbar sind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Funktion {
    EndgueltigLoeschen,
    SpeicherRueckfrage,
}

fn ist_falsch(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Schritt {
    pub sprecher: Sprecher,
    pub text: String,
    /// Hilfe-Stufe 1
    pub tipp: String,
    /// data-tutor-Ziele für Hilfe-Stufe 2/3. Es gilt das ERSTE Ziel, das gerade zu sehen ist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ziel: Option<Vec<String>>,
    /// Einwurf einer anderen Figur, der VOR dem Schritttext gezeigt wird
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub einwurf: Option<Satz>,
    pub bis: Bedingung,
    /// `true`: nicht aufpassen, dass man im Ordner bleibt, in dem der Schritt begann
    #[serde(default, skip_serializing_if = "ist_falsch")]
    pub ort_egal: bool,
    /// Diese Programme müssen offen sein (auch minimiert), siehe `fehlt`
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fenster: Vec<String>,
    /// Diese Programme müssen offen und zu sehen sein
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sichtbar: Vec<String>,
    /// Diese Datei (Pfad beim Start) muss kopiert in der Zwischenablage liegen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ablage: Option<String>,
}

/// Übungsflächen für Quest 0–2 (keine Windows-Optik).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpielId {
    Zeiger,
    Zeigen,
    Klicken,
    Doppelklick,
    Rechtsklick,
    Ziehen,
    Mausrad,
    Tasten,
    Name,
    Radiergummi,
    Grossschreiben,
}

impl SpielId {
    /// Wird in dieser Übung mit der Tastatur gearbeitet (sonst: Maus)?
    pub fn mit_tastatur(self) -> bool {
        matches!(self, Self::Tasten | Self::Name | Self::Radiergummi | Self::Grossschreiben)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "typ", rename_all = "lowercase")]
pub enum Buehne {
    Desktop,
    Spiel { spiel: SpielId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImPapierkorb {
    pub name: String,
    pub herkunft: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Start {
    /// Pfad, den der Explorer zu Beginn zeigt (bei Spielen egal)
    pub ort: String,
    pub explorer_offen: bool,
    /// Pfade; Ordner enden mit „/“
    pub pfade: Vec<String>,
    /// Inhalt von Textdateien aus `pfade`. Nur Dateien mit Inhalt lassen sich im Editor öffnen.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub inhalte: IndexMap<String, String>,
    /// Dinge, die schon im Papierkorb liegen
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub papierkorb: Vec<ImPapierkorb>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub freigeschaltet: Vec<Funktion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Lektion {
    pub id: String,
    pub station: String,
    pub titel: String,
    /// Wo geübt wird. Standard: der simulierte Windows-Desktop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buehne: Option<Buehne>,
    /// Für Menschen, die noch nicht klicken können: Alles geht ohne Klick weiter, Vorlesen ist immer an.
    #[serde(default, skip_serializing_if = "ist_falsch")]
    pub ohne_klick: bool,
    /// „Das kannst du jetzt: …“ für den Lernpass
    pub kann_jetzt: String,
    /// Satz am Ende, der neugierig auf die nächste Aufgabe macht
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ueberleitung: Option<Satz>,
    pub beschreibung: String,
    pub start: Start,
    pub intro: Vec<Satz>,
    pub schritte: Vec<Schritt>,
    /// Dateien und Ordner (Pfade), die an ihrem Platz bleiben müssen. Äußere Ordner zuerst.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bleibt: Vec<String>,
    /// Ist das erfüllt, ist die Lektion sofort fertig. Fehlt es, endet sie mit dem letzten Schritt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ziel: Option<Bedingung>,
    pub erfolg: Vec<Satz>,
}

// ---------- Quests ----------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Belohnung {
    pub titel: String,
    pub beschreibung: String,
    pub symbol: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quest {
    pub id: String,
    pub nummer: u32,
    pub titel: String,
    /// Name der Station, z. B. „Die Maus“
    pub station: String,
    /// Kurze Szene am Anfang der Quest
    pub anfang: Vec<Satz>,
    /// Kleine Feier am Ende
    pub ende: Vec<Satz>,
    /// Lektions-IDs in empfohlener Reihenfolge
    pub lektionen: Vec<String>,
    /// Stück für die Ausstellungswand
    pub belohnung: Belohnung,
}
