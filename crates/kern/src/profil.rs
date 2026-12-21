//! Profile: Daten, Prüfung, Export und Import. Wo sie gespeichert werden, entscheidet die Oberfläche.
//! Format und Feldnamen sind dieselben wie in der früheren Browser-Fassung; deren Exportdateien passen weiter.

use serde::Serialize;
use serde_json::{Value, json};

use crate::quests::QUESTS;

pub const SYMBOLE: [&str; 12] = ["🌻", "🐟", "🌳", "⭐", "🐱", "🚲", "🍎", "🎵", "☂️", "🦋", "⚓", "🏠"];

const DATEI_FORMAT: &str = "pc-werkstatt-profil";
pub const NAME_MAX: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profil {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub sprache: bool,
    /// Beim Anklicken des Profils auf Vollbild schalten
    pub vollbild: bool,
    /// 600, 900 oder 1300
    pub doppelklick_ms: u32,
    pub erledigt: Vec<String>,
    /// Zuletzt gestartete Lektion (für „Letztes Mal …“)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letzte_lektion: Option<String>,
    /// IDs der Quests, deren Anfangsszene schon gezeigt wurde
    pub begonnene_quests: Vec<String>,
}

fn ohne_doppelte(l: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut r: Vec<String> = vec![];
    for x in l {
        if !r.contains(&x) {
            r.push(x);
        }
    }
    r
}

/// Kürzt wie das Eingabefeld (maxlength zählt UTF-16-Einheiten), ohne ein Zeichen zu zerteilen.
fn kuerze(s: &str, max: usize) -> String {
    let mut n = 0;
    s.chars().take_while(|c| { n += c.len_utf16(); n <= max }).collect()
}

impl Profil {
    pub fn neu(id: String, name: &str, symbol: &str) -> Self {
        Self {
            id,
            name: name.into(),
            symbol: symbol.into(),
            sprache: true,
            vollbild: true,
            doppelklick_ms: 600,
            erledigt: vec![],
            letzte_lektion: None,
            begonnene_quests: vec![],
        }
    }

    /// Bringt gespeicherte oder importierte Daten in Form. `None`: Das ist kein Profil.
    pub fn aus_json(p: &Value) -> Option<Self> {
        let text = |k: &str| p.get(k).and_then(Value::as_str).map(String::from);
        let texte = |k: &str| {
            let l = p.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            ohne_doppelte(l.iter().filter_map(Value::as_str).map(String::from))
        };
        let erledigt = texte("erledigt");
        // Quests, in denen schon etwas erledigt wurde, gelten als begonnen.
        let abgeleitet = QUESTS.iter().filter(|q| q.lektionen.iter().any(|l| erledigt.contains(l))).map(|q| q.id.clone());
        Some(Self {
            id: text("id").filter(|x| !x.is_empty())?,
            name: text("name")?,
            symbol: text("symbol").unwrap_or_else(|| SYMBOLE[0].into()),
            sprache: p.get("sprache") != Some(&Value::Bool(false)),
            vollbild: p.get("vollbild") != Some(&Value::Bool(false)),
            doppelklick_ms: match p.get("doppelklickMs").and_then(Value::as_f64) {
                Some(900.0) => 900,
                Some(1300.0) => 1300,
                _ => 600,
            },
            begonnene_quests: ohne_doppelte(texte("begonneneQuests").into_iter().chain(abgeleitet)),
            erledigt,
            letzte_lektion: text("letzteLektion"),
        })
    }

    /// Dateiname und Inhalt der Exportdatei. Die `id` bleibt gleich: So erkennt der andere PC das Profil wieder.
    /// `datum`: JJJJ-MM-TT
    pub fn als_datei(&self, datum: &str) -> (String, String) {
        let name: String = self.name.chars().filter(|c| c.is_alphanumeric() || " _-".contains(*c)).collect();
        let name = if name.trim().is_empty() { "ohne Namen" } else { name.trim() };
        let inhalt = json!({ "format": DATEI_FORMAT, "version": 1, "profil": self });
        (format!("PC-Werkstatt Profil {name} {datum}.json"), serde_json::to_string_pretty(&inhalt).unwrap())
    }
}

/// Liest die gespeicherte Liste; Unbrauchbares wird übersprungen.
pub fn lies_liste(json: &str) -> Vec<Profil> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    v.as_array().map(|l| l.iter().filter_map(Profil::aus_json).collect()).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportErgebnis {
    Neu(Profil),
    Ergaenzt(Profil),
    Unveraendert(Profil),
    Fehler,
}

/// Übernimmt ein Profil aus einer Exportdatei. Ist es auf diesem PC schon da, kommt der Lernstand dazu:
/// Was hier schon geschafft ist, geht nie verloren; Name, Bild und Einstellungen bleiben.
pub fn importiere(liste: &mut Vec<Profil>, inhalt: &str) -> ImportErgebnis {
    let data: Value = serde_json::from_str(inhalt.trim_start_matches('\u{feff}')).unwrap_or_default();
    let neu = (data.get("format").and_then(Value::as_str) == Some(DATEI_FORMAT))
        .then(|| data.get("profil").and_then(Profil::aus_json))
        .flatten()
        .filter(|p| !p.name.trim().is_empty());
    let Some(mut neu) = neu else { return ImportErgebnis::Fehler };

    let Some(alt) = liste.iter_mut().find(|p| p.id == neu.id) else {
        neu.name = kuerze(neu.name.trim(), NAME_MAX);
        if !SYMBOLE.contains(&neu.symbol.as_str()) {
            neu.symbol = SYMBOLE[0].into();
        }
        liste.push(neu.clone());
        return ImportErgebnis::Neu(neu);
    };
    let vorher = alt.erledigt.len();
    alt.erledigt = ohne_doppelte(alt.erledigt.drain(..).chain(neu.erledigt));
    if alt.erledigt.len() == vorher {
        return ImportErgebnis::Unveraendert(alt.clone());
    }
    alt.letzte_lektion = neu.letzte_lektion.or(alt.letzte_lektion.take());
    alt.begonnene_quests = ohne_doppelte(alt.begonnene_quests.drain(..).chain(neu.begonnene_quests));
    ImportErgebnis::Ergaenzt(alt.clone())
}
