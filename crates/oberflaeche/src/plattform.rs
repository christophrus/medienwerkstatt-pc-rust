//! Alles, was vom Programmfenster abhängt: Vollbild, Dateien, Kontextmenü.
//! Im Windows-Programm übernimmt das die Hülle (crates/app). In der Vorschau im Browser gehen die Wege des Browsers.

use std::sync::LazyLock;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{KeyboardEvent, MouseEvent};

use crate::helfer::{ist_eingabefeld, lausche};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(befehl: &str, werte: JsValue) -> Result<JsValue, JsValue>;
}

/// Läuft die Oberfläche im Windows-Programm?
pub fn im_programm() -> bool {
    js_sys::Reflect::has(&window(), &"__TAURI__".into()).unwrap_or(false)
}

fn werte(liste: &[(&str, JsValue)]) -> JsValue {
    let o = js_sys::Object::new();
    for (k, v) in liste {
        let _ = js_sys::Reflect::set(&o, &(*k).into(), v);
    }
    o.into()
}

// ---------- Vollbild ----------

/// Im Browser nur direkt in einem Klick aufrufen. Klappt es nicht, bleibt einfach das Fenster.
pub fn setze_vollbild(an: bool) {
    if im_programm() {
        spawn_local(async move {
            let _ = invoke("setze_vollbild", werte(&[("an", an.into())])).await;
        });
    } else if an && document().fullscreen_element().is_none() {
        if let Some(e) = document().document_element() {
            let _ = e.request_fullscreen();
        }
    } else if !an && document().fullscreen_element().is_some() {
        document().exit_fullscreen();
    }
}

/// Schließt das Programmfenster (im Browser ohne Wirkung).
pub fn beende() {
    spawn_local(async {
        let _ = invoke("beende", JsValue::UNDEFINED).await;
    });
}

// ---------- Neue Versionen ----------

/// Eine neuere Version von GitHub
#[derive(Clone, PartialEq)]
pub struct Neu {
    pub version: String,
    /// Schon eingerichtet, gilt ab dem nächsten Start. Sonst darf das Programm seine Datei nicht ändern.
    pub bereit: bool,
}

static VERSION: LazyLock<ArcRwSignal<Option<String>>> = LazyLock::new(|| ArcRwSignal::new(None));
static NEU: LazyLock<ArcRwSignal<Option<Neu>>> = LazyLock::new(|| ArcRwSignal::new(None));

/// Version des laufenden Programms (im Browser unbekannt)
pub fn version() -> Option<String> {
    VERSION.get()
}

pub fn neue_version() -> Option<Neu> {
    NEU.get()
}

/// Fragt die Hülle; das Laden dauert, die Oberfläche läuft währenddessen normal weiter.
fn suche_update() {
    spawn_local(async {
        VERSION.set(invoke("version", JsValue::UNDEFINED).await.ok().and_then(|v| v.as_string()));
        let Ok(neu) = invoke("suche_update", JsValue::UNDEFINED).await else { return };
        let feld = |name: &str| js_sys::Reflect::get(&neu, &name.into()).ok();
        if let Some(version) = feld("version").and_then(|v| v.as_string()) {
            NEU.set(Some(Neu { version, bereit: feld("bereit").is_some_and(|b| b.is_truthy()) }));
        }
    });
}

/// Beendet das Programm und startet die neue Version.
pub fn starte_neu() {
    spawn_local(async {
        let _ = invoke("starte_neu", JsValue::UNDEFINED).await;
    });
}

/// Einmal beim Programmstart aufrufen, vor allen anderen Hörern.
pub fn starte() {
    if !im_programm() {
        return;
    }
    let hoerer = (
        // Vollbild gibt es nur über die Einstellungen, nicht über die Taste des eingebauten Browsers.
        lausche(&window(), "keydown", true, |e: KeyboardEvent| {
            if e.key() == "F11" {
                e.prevent_default();
            }
        }),
        // Das Menü des eingebauten Browsers („Neu laden“, „Untersuchen“ …) würde beim Üben verwirren.
        lausche(&window(), "contextmenu", false, |e: MouseEvent| {
            if !ist_eingabefeld(&e) {
                e.prevent_default();
            }
        }),
    );
    std::mem::forget(hoerer); // gelten, solange das Programm läuft
    suche_update();
}

// ---------- Dateien und Drucken ----------

/// Legt eine Datei im Ordner „Downloads“ ab. `false`: hat nicht geklappt
pub async fn speichere_download(name: String, inhalt: String) -> bool {
    if im_programm() {
        let w = werte(&[("name", name.into()), ("inhalt", inhalt.into())]);
        return invoke("speichere_download", w).await.is_ok();
    }
    let lade = || -> Result<(), JsValue> {
        let art = web_sys::BlobPropertyBag::new();
        art.set_type("application/json");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&js_sys::Array::of1(&inhalt.into()), &art)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let a: web_sys::HtmlAnchorElement = document().create_element("a")?.unchecked_into();
        a.set_href(&url);
        a.set_download(&name);
        a.click();
        set_timeout(move || drop(web_sys::Url::revoke_object_url(&url)), std::time::Duration::from_secs(10));
        Ok(())
    };
    lade().is_ok()
}

/// Startparameter, z. B. `index.html?sprachlog`
pub fn startparameter() -> String {
    location().search().unwrap_or_default()
}
