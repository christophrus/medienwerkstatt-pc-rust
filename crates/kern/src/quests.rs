//! Die Rahmengeschichte „Die Ausstellung“ (daten/quests.json): Die Werkstatt plant eine Fotoausstellung
//! vom Sommerfest. Klaus soll helfen, kennt sich aber mit Computern nicht aus. Ilona zeigt ihm (und uns) alles.
//!
//! Platzhalter in Texten: `{name}` = Name aus dem Profil.

use std::sync::LazyLock;

use crate::typen::Quest;

pub static QUESTS: LazyLock<Vec<Quest>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../daten/quests.json")).expect("quests.json ist gültig"));

pub fn quest_fuer(lektion: &str) -> Option<&'static Quest> {
    QUESTS.iter().find(|q| q.lektionen.iter().any(|l| l == lektion))
}

/// Was bei der Feier am Ende der Station gesprochen wird
pub fn feier_text(q: &Quest) -> String {
    format!("Geschafft! Ein neues Stück für die Ausstellung: {} – {}", q.belohnung.titel, q.belohnung.beschreibung)
}

/// Text mit Platzhaltern füllen.
pub fn fuelle(text: &str, name: &str) -> String {
    text.replace("{name}", name)
}
