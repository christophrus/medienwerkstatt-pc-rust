//! Mitgelieferte Lektionen (daten/lektionen.json), fest in das Programm eingebaut.

use std::sync::LazyLock;

use crate::typen::Lektion;

pub static LEKTIONEN: LazyLock<Vec<Lektion>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../daten/lektionen.json")).expect("lektionen.json ist gültig"));

pub fn lektion(id: &str) -> Option<&'static Lektion> {
    LEKTIONEN.iter().find(|l| l.id == id)
}
