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
fn im_programm() -> bool {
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

static VOLLBILD: LazyLock<ArcRwSignal<bool>> = LazyLock::new(|| ArcRwSignal::new(false));

/// Ist gerade Vollbild?
pub fn vollbild() -> bool {
    VOLLBILD.get()
}

pub fn vollbild_moeglich() -> bool {
    im_programm() || document().fullscreen_enabled()
}

/// Im Browser nur direkt in einem Klick aufrufen. Klappt es nicht, bleibt einfach das Fenster.
pub fn setze_vollbild(an: bool) {
    if im_programm() {
        spawn_local(async move {
            if invoke("setze_vollbild", werte(&[("an", an.into())])).await.is_ok() {
                VOLLBILD.set(an);
            }
        });
    } else if an && document().fullscreen_element().is_none() {
        if let Some(e) = document().document_element() {
            let _ = e.request_fullscreen();
        }
    } else if !an && document().fullscreen_element().is_some() {
        document().exit_fullscreen();
    }
}

fn frage_vollbild() {
    if im_programm() {
        spawn_local(async {
            if let Ok(an) = invoke("ist_vollbild", werte(&[])).await {
                VOLLBILD.set(an.is_truthy());
            }
        });
    } else {
        VOLLBILD.set(document().fullscreen_element().is_some());
    }
}

/// Einmal beim Programmstart aufrufen, vor allen anderen Hörern.
pub fn starte() {
    let mut hoerer = vec![
        lausche(&window(), "resize", false, |_: web_sys::Event| frage_vollbild()),
        lausche(&document(), "fullscreenchange", false, |_: web_sys::Event| frage_vollbild()),
    ];
    if im_programm() {
        frage_vollbild();
        hoerer.push(lausche(&window(), "keydown", true, |e: KeyboardEvent| match e.key().as_str() {
            "F11" => {
                e.prevent_default();
                if !e.repeat() {
                    setze_vollbild(!VOLLBILD.get_untracked());
                }
            }
            // Esc schließt zuerst Menüs, Fenster und Eingaben. Nur wenn es dort nichts zu tun gab, endet das Vollbild.
            "Escape" if VOLLBILD.get_untracked() => queue_macrotask(move || {
                if !e.default_prevented() {
                    setze_vollbild(false);
                }
            }),
            _ => {}
        }));
        // Das Menü des eingebauten Browsers („Neu laden“, „Untersuchen“ …) würde beim Üben verwirren.
        hoerer.push(lausche(&window(), "contextmenu", false, |e: MouseEvent| {
            if !ist_eingabefeld(&e) {
                e.prevent_default();
            }
        }));
    }
    std::mem::forget(hoerer); // gelten, solange das Programm läuft
}

fn queue_macrotask(f: impl FnOnce() + 'static) {
    set_timeout(f, std::time::Duration::ZERO);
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
