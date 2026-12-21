//! Vergleich mit der ursprünglichen TypeScript-Fassung: `original.json` enthält zufällige Bedienfolgen und zu
//! jedem Handgriff eine Prüfsumme über Zustand, Ereignisse, Bedingungen und „Hoppla!“-Hinweise, erzeugt mit dem
//! Original (Stand 0.2.0). Wer das Verhalten oder Lektionstexte absichtlich ändert, macht diese Aufzeichnung ungültig.
//!
//! `VERGLEICH=<datei>` prüft eine andere Aufzeichnung (mit Klartext im dritten Feld zeigt sie die Unterschiede).

use std::cell::RefCell;
use std::rc::Rc;

use pw_kern::abweg::abweg;
use pw_kern::bedingungen::erfuellt;
use pw_kern::lektionen::lektion;
use pw_kern::store::{self, Antwort};
use pw_kern::typen::*;
use serde_json::{Value, json};

/// Schlüssel sortiert, ganze Zahlen ohne „.0“ – wie im Generator
fn kanonisch(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut k: Vec<_> = m.iter().collect();
            k.sort_by_key(|(k, _)| k.encode_utf16().collect::<Vec<_>>());
            // JavaScript stellt Schlüssel, die ganze Zahlen sind, nach vorn; hier kommen keine vor.
            Value::Object(k.into_iter().map(|(k, v)| (k.clone(), kanonisch(v))).collect())
        }
        Value::Array(a) => a.iter().map(kanonisch).collect(),
        Value::Number(n) => n.as_f64().filter(|f| f.fract() == 0.0).map_or(v.clone(), |f| json!(f as i64)),
        _ => v.clone(),
    }
}

fn fnv(t: &str) -> String {
    let h = t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{h:x}")
}

fn fuehre_aus(op: &[Value]) {
    let t = |i: usize| op[i].as_str().unwrap();
    let l = |i: usize| -> Vec<String> { serde_json::from_value(op[i].clone()).unwrap() };
    match t(0) {
        "start" => {}
        "navigate" => store::navigate(t(1)),
        "navigateUp" => store::navigate_up(),
        "openExplorer" => store::open_explorer(op.get(1).and_then(Value::as_str)),
        "closeExplorer" => store::close_explorer(),
        "selectMany" => store::select_many(l(1)),
        "zugDaneben" => store::zug_daneben(op[1].as_bool().unwrap()),
        "verschiebe" => store::verschiebe(&l(1), t(2)),
        "createFolder" => store::create_folder(t(1)),
        "createTextFile" => store::create_text_file(t(1)),
        "startRename" => store::start_rename(t(1)),
        "cancelRename" => store::cancel_rename(),
        "rename" => store::rename(t(1), t(2)),
        "copy" => store::copy(&l(1)),
        "cut" => store::cut(&l(1)),
        "paste" => {
            store::paste(t(1));
        }
        "remove" => store::remove(&l(1)),
        "restore" => store::restore(&l(1)),
        "purge" => store::purge(t(1)),
        "open" => store::open(t(1)),
        "openProgram" => store::open_program(t(1)),
        "closeProgram" => store::close_program(t(1)),
        "minimizeWindow" => store::minimize_window(t(1)),
        "toggleMaximize" => store::toggle_maximize(t(1)),
        "activateWindow" => store::activate_window(t(1)),
        "taskbarClick" => store::taskbar_click(t(1)),
        "setWindowRect" => {
            let z = |k: &str| op[2][k].as_f64().unwrap();
            store::set_window_rect(t(1), Rechteck { x: z("x"), y: z("y"), w: z("w"), h: z("h") })
        }
        "windowMoved" => store::window_moved(t(1)),
        "openStartmenue" => store::open_startmenue(),
        "toggleStartmenue" => store::toggle_startmenue(),
        "closeStartmenue" => store::close_startmenue(),
        "oeffneSpeichernUnter" => store::oeffne_speichern_unter(None),
        "speichernOrt" => store::speichern_ort(t(1)),
        "speichereUnter" => store::speichere_unter(t(1)),
        "speichernAbbrechen" => store::speichern_abbrechen(),
        "speichereEditor" => {
            store::speichere_editor(None);
        }
        "setEditorText" => store::set_editor_text(t(1).into()),
        "beantworteRueckfrage" => store::beantworte_rueckfrage(match t(1) {
            "speichern" => Antwort::Speichern,
            "nicht-speichern" => Antwort::NichtSpeichern,
            _ => Antwort::Abbrechen,
        }),
        x => panic!("unbekannter Handgriff {x}"),
    }
}

#[test]
fn verhaelt_sich_wie_das_original() {
    let datei = std::env::var("VERGLEICH").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/original.json").into());
    let laeufe: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(datei).unwrap()).unwrap();
    let events: Rc<RefCell<Vec<Ereignis>>> = Rc::default();
    let e = events.clone();
    store::on_event(move |ev| e.borrow_mut().push(ev.clone()));

    let mut geprueft = 0;
    for (nr, lauf) in laeufe.iter().enumerate() {
        let l = lektion(lauf["lektion"].as_str().unwrap()).unwrap();
        store::load_lesson(&l.start);
        for (i, satz) in lauf["ops"].as_array().unwrap().iter().enumerate() {
            let op = satz[0].as_array().unwrap();
            events.borrow_mut().clear();
            fuehre_aus(op);
            let ev = events.borrow().clone();
            let ist = store::mit(|s| {
                let pruefe = |b: &Bedingung| -> Vec<bool> {
                    std::iter::once(None).chain(ev.iter().map(Some)).map(|e| erfuellt(b, s, e)).collect()
                };
                let schritte: Vec<_> =
                    l.schritte.iter().enumerate().map(|(n, x)| json!([abweg(l, n, s), pruefe(&x.bis)])).collect();
                let kinder: Vec<_> = s.children_of(&s.explorer.location).iter().map(|n| &n.name).collect();
                kanonisch(&json!({
                    "events": ev, "state": s, "nodes": s.nodes.keys().collect::<Vec<_>>(),
                    "fenster": s.fenster.keys().collect::<Vec<_>>(), "kinder": kinder, "schritte": schritte,
                    "ziel": l.ziel.as_ref().map_or(vec![false; ev.len() + 1], pruefe),
                }))
            });
            let text = ist.to_string();
            if fnv(&text) != satz[1] {
                let wo = format!("Lauf {nr} ({}), Handgriff {i}: {}", l.id, satz[0]);
                if let Some(soll) = satz.get(2).and_then(Value::as_str) {
                    let soll: Value = serde_json::from_str(soll).unwrap();
                    for (k, v) in soll.as_object().unwrap() {
                        assert_eq!(v, &ist[k], "{wo}: {k}");
                    }
                }
                panic!("{wo}: weicht ab\n{text}");
            }
            geprueft += 1;
        }
    }
    println!("{geprueft} Handgriffe verglichen");
    assert!(geprueft > 1000);
}
