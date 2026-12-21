//! Lektionen, Sprechtexte, Sortierung und Profile gegen die ursprüngliche Fassung (`texte.json`) und gegen sich selbst.

use pw_kern::lektionen::{LEKTIONEN, lektion};
use pw_kern::profil::{ImportErgebnis, Profil, importiere, lies_liste};
use pw_kern::quests::QUESTS;
use pw_kern::sortierung::vergleiche;
use pw_kern::sprechtexte::{Aufnahme, sprechtexte};
use serde_json::{Value, json};

fn texte() -> Value {
    serde_json::from_str(include_str!("texte.json")).unwrap()
}

/// Beim Einlesen darf nichts verlorengehen, auch kein unbekanntes Feld.
#[test]
fn daten_ueberstehen_den_rundlauf() {
    let l: Value = serde_json::from_str(include_str!("../daten/lektionen.json")).unwrap();
    for (roh, l) in l.as_array().unwrap().iter().zip(LEKTIONEN.iter()) {
        assert_eq!(*roh, serde_json::to_value(l).unwrap(), "{}", l.id);
    }
    let q: Value = serde_json::from_str(include_str!("../daten/quests.json")).unwrap();
    assert_eq!(q, serde_json::to_value(&*QUESTS).unwrap());
    for q in QUESTS.iter() {
        assert!(q.lektionen.iter().all(|l| lektion(l).is_some()), "{}", q.id);
    }
}

#[test]
fn sprechtexte_wie_im_original() {
    let t = texte();
    for q in QUESTS.iter() {
        assert_eq!(t["sprechtexte"][&q.id], serde_json::to_value(sprechtexte(&q.id)).unwrap()
            .as_array().unwrap().iter().map(|s| json!({"figur": s["sprecher"], "text": s["text"]})).collect::<Value>());
    }
    assert!(sprechtexte("gibt-es-nicht").is_none());
}

#[test]
fn aufnahmen_sind_vorhanden() {
    let a: Vec<Aufnahme> = serde_json::from_str(include_str!("../daten/aufnahmen.json")).unwrap();
    let ordner = concat!(env!("CARGO_MANIFEST_DIR"), "/../oberflaeche/statisch/stimmen/");
    assert!(!a.is_empty());
    for x in a {
        assert!(std::path::Path::new(ordner).join(&x.datei).exists(), "{}", x.datei);
    }
}

#[test]
fn sortiert_wie_localecompare() {
    let t = texte();
    let mut n: Vec<&str> = t["namen"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    n.sort_by(|a, b| vergleiche(a, b));
    assert_eq!(json!(n), t["sortiert"]);
}

#[test]
fn profile_pruefen_und_mitnehmen() {
    let l = lies_liste(r#"[{"id":"p1","name":"Eva","erledigt":["q1-klick","q1-klick",5],"doppelklickMs":900},{"id":""},7]"#);
    assert_eq!(l.len(), 1);
    assert_eq!((l[0].erledigt.len(), l[0].doppelklick_ms, l[0].sprache, l[0].vollbild), (1, 900, true, true));
    assert!(lies_liste("kaputt").is_empty());

    let mut da = vec![Profil { erledigt: vec!["a".into()], ..Profil::neu("p1".into(), "Eva", "🐟") }];
    let mut anderswo = da[0].clone();
    anderswo.name = "Eva M./:".into();
    anderswo.erledigt = vec!["b".into()];
    anderswo.letzte_lektion = Some("b".into());
    let (datei, inhalt) = anderswo.als_datei("2026-01-02");
    assert_eq!(datei, "PC-Werkstatt Profil Eva M 2026-01-02.json");
    let ImportErgebnis::Ergaenzt(p) = importiere(&mut da, &inhalt) else { panic!() };
    assert_eq!((p.name.as_str(), p.erledigt.len(), p.letzte_lektion.as_deref()), ("Eva", 2, Some("b")));
    assert!(matches!(importiere(&mut da, &inhalt), ImportErgebnis::Unveraendert(_)));
    let mut leer = vec![];
    assert!(matches!(importiere(&mut leer, &inhalt), ImportErgebnis::Neu(p) if p == anderswo));
    for x in ["", "{}", "[]", r#"{"format":"pc-werkstatt-profil","profil":{"id":"x","name":"  "}}"#] {
        assert_eq!(importiere(&mut da, x), ImportErgebnis::Fehler);
    }
}
