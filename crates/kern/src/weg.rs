//! Hilfsfunktionen für den Lernweg: robust gegen Lektionen, die (noch) nicht existieren.

use crate::lektionen::lektion;
use crate::quests::QUESTS;
use crate::typen::Quest;

fn vorhandene(q: &'static Quest) -> impl Iterator<Item = &'static str> {
    q.lektionen.iter().map(String::as_str).filter(|id| lektion(id).is_some())
}

/// Alle vorhandenen Lektions-IDs in Wegreihenfolge.
pub fn alle_ids() -> Vec<&'static str> {
    QUESTS.iter().flat_map(vorhandene).collect()
}

/// Empfohlene nächste Aufgabe: die erste noch nicht erledigte auf dem Weg
pub fn naechste_vorhandene(erledigt: &[String]) -> Option<&'static str> {
    alle_ids().into_iter().find(|id| !erledigt.iter().any(|e| e == id))
}

/// Aufgabe nach `id` (über Quest-Grenzen hinweg)
pub fn folge_vorhanden(id: &str) -> Option<&'static str> {
    alle_ids().into_iter().skip_while(|x| *x != id).nth(1)
}

/// Vorherige Aufgabe in derselben Quest
pub fn vorher_in_quest(id: &str) -> Option<&'static str> {
    let q = QUESTS.iter().find(|q| q.lektionen.iter().any(|l| l == id))?;
    let ids: Vec<_> = vorhandene(q).collect();
    let i = ids.iter().position(|x| *x == id)?;
    i.checked_sub(1).map(|i| ids[i])
}

/// Noch keine Aufgabe geschafft, in der man „Los geht’s“ klicken muss? Dann wird der Knopf unten rechts erklärt.
pub fn knopf_noch_neu(erledigt: &[String]) -> bool {
    !erledigt.iter().filter_map(|id| lektion(id)).any(|l| !l.ohne_klick)
}

pub fn quest_fertig(q: &Quest, erledigt: &[String]) -> bool {
    !q.lektionen.is_empty() && q.lektionen.iter().all(|id| erledigt.contains(id))
}

pub fn quest_vorhanden(q: &'static Quest) -> bool {
    vorhandene(q).next().is_some()
}

pub fn alle_erledigt(erledigt: &[String]) -> bool {
    QUESTS.iter().all(|q| quest_fertig(q, erledigt))
}
