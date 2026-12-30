//! Tastatur der Übungen: Tastendrücke melden und die große Bildschirm-Tastatur zeichnen.

use leptos::prelude::*;
use pw_kern::store::emit;
use pw_kern::typen::{Ereignis, EreignisTyp};
use web_sys::KeyboardEvent;

use crate::helfer::{ist_eingabefeld, lausche_hier, wecker};

/// Drückt die Taste genau ein Zeichen? (Buchstabe, Ziffer, Leertaste …)
pub fn zeichen(e: &KeyboardEvent) -> Option<char> {
    let key = e.key();
    let mut z = key.chars();
    z.next().filter(|_| z.next().is_none())
}

/// Taste (`KeyboardEvent.key`) → Kennung der Bildschirm-Taste
pub fn tasten_id(key: &str) -> String {
    if key == " " { "leer".into() } else { key.to_lowercase() }
}

/// Tasten, deren gewohnte Wirkung (rollen, zurückgehen …) in der Übung stören würde
const GESPERRT: [&str; 13] = [
    "Backspace", "Enter", "Tab", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Delete", "Home", "End", "PageUp",
    "PageDown", " ",
];

/// Welche Taste leuchtet kurz auf, und ist Umschalt gerade gedrückt?
#[derive(Clone, Copy)]
pub struct Tastenlicht {
    licht: RwSignal<Option<String>>,
    umschalt: RwSignal<bool>,
}

/// Meldet jede Taste (ohne Wiederholungen) und ruft dann den Handler.
pub fn tastatur(mut on_taste: impl FnMut(&KeyboardEvent) + 'static) -> Tastenlicht {
    let licht = RwSignal::new(None);
    let umschalt = RwSignal::new(false);
    let timer = wecker();
    let w = window();
    lausche_hier(&w, "keydown", false, move |e: KeyboardEvent| {
        let key = e.key();
        let unklar = matches!(key.as_str(), "Dead" | "Unidentified" | "Process");
        if ist_eingabefeld(&e) || e.ctrl_key() || e.meta_key() || e.alt_key() || unklar || key == "Escape" {
            return;
        }
        if zeichen(&e).is_some() || GESPERRT.contains(&key.as_str()) {
            e.prevent_default();
        }
        if !e.repeat() {
            emit(Ereignis { text: Some(key.clone()), ..Ereignis::neu(EreignisTyp::Taste) });
        }
        if key == "Shift" {
            umschalt.set(true);
        }
        licht.set(Some(tasten_id(&key)));
        timer.stelle(380, move || licht.set(None));
        on_taste(&e);
    });
    lausche_hier(&w, "keyup", false, move |e: KeyboardEvent| {
        if e.key() == "Shift" {
            umschalt.set(false);
        }
    });
    lausche_hier(&w, "blur", false, move |_: web_sys::Event| umschalt.set(false));
    Tastenlicht { licht, umschalt }
}

/// Name im Ereignis „geklickt“, wenn jemand die gezeichnete Tastatur anklickt
pub const BILDTASTATUR: &str = "Bildtastatur";

const REIHEN: [&str; 3] = ["qwertzuiopü", "asdfghjklöä", "yxcvbnmß"];

/// Vereinfachte, große Bildschirm-Tastatur
#[component]
pub fn Bildtastatur(
    /// sanft hervorgehobene Tasten (die erste ist das Ziel für den Tutor)
    #[prop(into)]
    markiert: Signal<Vec<String>>,
    licht: Tastenlicht,
) -> impl IntoView {
    let taste = move |id: String, extra: &'static str, zeichen: String, name: &'static str| {
        let id = StoredValue::new(id);
        let ist = move |x: &String| id.with_value(|id| x == id);
        let klasse = move || {
            let an = licht.licht.with(|l| l.as_ref().is_some_and(ist))
                || (licht.umschalt.get() && id.with_value(|id| id == "shift"));
            format!(
                "bn-tk {extra}{}{}",
                if markiert.with(|m| m.iter().any(ist)) { " bn-tk-markiert" } else { "" },
                if an { " bn-tk-an" } else { "" },
            )
        };
        let naechste = Memo::new(move |_| markiert.with(|m| m.first().is_some_and(ist)));
        view! {
            <div class=klasse data-tutor=format!("taste:{}", id.get_value())>
                {zeichen}
                {(!name.is_empty()).then(|| view! { <small>{name}</small> })}
                {move || {
                    naechste.get().then(|| view! { <span class="bn-tk-ziel" data-tutor="taste:naechste" /> })
                }}
            </div>
        }
    };
    let breit = move |id: &str, z: &str, name| taste(id.into(), "bn-tk-breit", z.into(), name);

    // Wer auf das Bild klickt, statt zu tippen, sieht es direkt dort (Ilona sagt es auch, siehe tutor/lektion.rs).
    let geklickt = RwSignal::new(false);
    Effect::new(move |_| {
        if licht.licht.with(Option::is_some) {
            geklickt.set(false);
        }
    });
    let auf_bild = move |_| {
        geklickt.set(true);
        emit(Ereignis::mit_name(EreignisTyp::Geklickt, BILDTASTATUR));
    };

    view! {
        <div class="bn-tastatur" on:pointerdown=auf_bild>
            <div class=move || if geklickt.get() { "bn-tk-hinweis bn-tk-hinweis-an" } else { "bn-tk-hinweis" }>
                {move || {
                    if geklickt.get() {
                        "Das ist nur ein Bild. Drück auf deine echte Tastatur!"
                    } else {
                        "Nur ein Bild zum Suchen. Gedrückt wird auf der echten Tastatur."
                    }
                }}
            </div>
            {REIHEN
                .into_iter()
                .enumerate()
                .map(|(i, reihe)| {
                    let buchstaben = reihe
                        .chars()
                        .map(|c| {
                            let gross = if c == 'ß' { c.to_string() } else { c.to_uppercase().to_string() };
                            taste(c.to_string(), "", gross, "")
                        })
                        .collect_view();
                    view! {
                        <div class="bn-tk-reihe" style=format!("padding-left:{}cqw", i as f64 * 2.2)>
                            {(i == 2).then(|| breit("shift", "⇧", "Umschalt"))} {buchstaben}
                            {(i == 0).then(|| breit("backspace", "⌫", "Rücktaste"))}
                            {(i == 1).then(|| breit("enter", "↵", "Enter"))}
                        </div>
                    }
                })
                .collect_view()}
            <div class="bn-tk-reihe bn-tk-unten">
                {taste("leer".into(), "bn-tk-leer", String::new(), "Leertaste")}
            </div>
        </div>
    }
}
