//! Alle Texte, die in einer Station vorgelesen werden, mit Figur. Grundlage für `cargo werkzeug vertonen`.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::lektionen::lektion;
use crate::quests::{QUESTS, feier_text};
use crate::typen::{Satz, Sprecher};
use crate::weg::folge_vorhanden;

pub const GUT_GEMACHT: &str = "Gut gemacht!";
/// Kommt am Ende der letzten Aufgabe ohne Klicken: Ab jetzt geht es nicht mehr alles von allein weiter.
pub const KNOPF_ERKLAERUNG: &str = "Klicken kannst du jetzt! Darum gibt es ab jetzt unten rechts einen Knopf. Wenn es nicht weitergeht, schau immer dort nach. Klick jetzt auf „Weiter zur nächsten Aufgabe“.";

/// Wenn jemand die Tasten auf dem gezeichneten Bild anklickt
pub const ECHTE_TASTATUR: &str = "Die Tastatur auf dem Bildschirm ist nur ein Bild. Sie hilft dir beim Suchen. Drück die Taste bitte auf deiner echten Tastatur, die vor dir steht.";

/// Eine fertige Tonaufnahme (Eintrag in daten/aufnahmen.json)
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aufnahme {
    pub figur: Sprecher,
    pub text: String,
    pub datei: String,
}

/// Alle fertigen Aufnahmen (erzeugt mit `cargo werkzeug vertonen`)
pub static AUFNAHMEN: LazyLock<Vec<Aufnahme>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../daten/aufnahmen.json")).expect("aufnahmen.json ist gültig"));

/// `None`: Diese Station gibt es nicht.
pub fn sprechtexte(quest: &str) -> Option<Vec<Satz>> {
    let quest = QUESTS.iter().find(|q| q.id == quest)?;
    let mut alle: Vec<Satz> = vec![];
    let mut sag = |sprecher: Sprecher, text: &str| {
        let s = Satz { sprecher, text: text.into() };
        if !alle.contains(&s) {
            alle.push(s);
        }
    };
    quest.anfang.iter().for_each(|x| sag(x.sprecher, &x.text));
    for l in quest.lektionen.iter().filter_map(|id| lektion(id)) {
        l.intro.iter().for_each(|x| sag(x.sprecher, &x.text));
        for s in &l.schritte {
            if let Some(e) = &s.einwurf {
                sag(e.sprecher, &e.text);
            }
            sag(s.sprecher, &s.text);
            sag(Sprecher::Ilona, &s.tipp);
            sag(s.sprecher, GUT_GEMACHT);
        }
        l.erfolg.iter().chain(&l.ueberleitung).for_each(|x| sag(x.sprecher, &x.text));
        if l.ohne_klick && !folge_vorhanden(&l.id).and_then(lektion).is_some_and(|n| n.ohne_klick) {
            sag(Sprecher::Ilona, KNOPF_ERKLAERUNG);
        }
    }
    if quest.id == "q2" {
        sag(Sprecher::Ilona, ECHTE_TASTATUR);
    }
    quest.ende.iter().for_each(|x| sag(x.sprecher, &x.text));
    // Die Feier spricht, wer zuletzt dran war.
    sag(quest.ende.last().map_or(Sprecher::Ilona, |x| x.sprecher), &feier_text(quest));
    Some(alle)
}
