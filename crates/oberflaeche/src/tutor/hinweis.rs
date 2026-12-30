//! Zeigen, wo es weitergeht: ruhiger Rahmen um das Ziel (Hilfe-Stufe 2) und die zeigende Hand (Stufe 3).

use leptos::prelude::*;

use super::sprache::spricht_gerade;
use crate::helfer::{alle_ms, wecker};

/// So lange darf jemand den Knopf selbst suchen, bevor die Hand darauf zeigt.
const KNOPF_HILFE_MS: u32 = 10_000;

/// Wird wahr, wenn der Knopf nach dem Vorlesen (sonst nach der Lesezeit) 10 Sekunden lang nicht geklickt wurde.
pub fn knopf_hilfe(aktiv: Memo<bool>, text: Memo<String>, vorlesen: Memo<bool>) -> Memo<bool> {
    let da = RwSignal::new(false);
    let timer = wecker();
    Effect::new(move |_| {
        timer.halt();
        da.set(false);
        let zeichen = text.with(|t| t.chars().count() as u32);
        let lesezeit = if vorlesen.get() { 0 } else { zeichen * 90 };
        if aktiv.get() && !spricht_gerade() {
            timer.stelle(KNOPF_HILFE_MS + lesezeit, move || da.set(true));
        }
    });
    Memo::new(move |_| aktiv.get() && da.get())
}

const HAND: &str = r##"<circle cx="44" cy="62" r="3.5" fill="#6b5430"/>
<!-- Handgelenk -->
<rect x="24" y="96" width="34" height="18" rx="4" fill="#8aa7b3" stroke="#5f7d89" stroke-width="2"/>
<!-- Daumen -->
<ellipse cx="14" cy="76" rx="8" ry="13" transform="rotate(-25 14 76)" fill="#e8c9a0" stroke="#8a6a43" stroke-width="2"/>
<!-- Handfläche -->
<rect x="12" y="50" width="52" height="50" rx="16" fill="#e8c9a0" stroke="#8a6a43" stroke-width="2"/>
<!-- eingerollte Finger -->
<circle cx="44" cy="58" r="9" fill="#e8c9a0" stroke="#8a6a43" stroke-width="2"/>
<circle cx="54" cy="65" r="9" fill="#e8c9a0" stroke="#8a6a43" stroke-width="2"/>
<circle cx="60" cy="76" r="8" fill="#e8c9a0" stroke="#8a6a43" stroke-width="2"/>
<!-- Zeigefinger -->
<rect x="18" y="2" width="17" height="62" rx="8.5" fill="#e8c9a0" stroke="#8a6a43" stroke-width="2"/>
<line x1="22" y1="30" x2="31" y2="30" stroke="#8a6a43" stroke-width="1.5" stroke-linecap="round"/>"##;

/// Platz des Ziels auf dem Bildschirm, auf ganze Pixel gerundet
#[derive(Clone, Copy, PartialEq)]
struct Rahmen {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// Es gilt das erste Ziel, das es gerade gibt.
fn messen(ziele: &[String]) -> Option<Rahmen> {
    let el = ziele.iter().find_map(|z| {
        let z = z.replace('\\', "\\\\").replace('"', "\\\"");
        document().query_selector(&format!("[data-tutor=\"{z}\"]")).ok().flatten()
    })?;
    let b = el.get_bounding_client_rect();
    (b.width() != 0.0 || b.height() != 0.0).then(|| Rahmen {
        left: b.left().round(),
        top: b.top().round(),
        width: b.width().round(),
        height: b.height().round(),
    })
}

fn fenstermass(wert: Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>) -> f64 {
    wert.ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

#[component]
pub fn Hinweis(
    ziele: Vec<String>,
    #[prop(into)] hand: Signal<bool>,
    /// Für Knöpfe: von unten an den Rand zeigen, ohne Faden, damit alle Texte lesbar bleiben
    #[prop(optional)]
    am_rand: bool,
) -> impl IntoView {
    let gemessen = RwSignal::new(messen(&ziele));
    alle_ms(200, move || {
        let neu = messen(&ziele);
        if gemessen.get_untracked() != neu {
            gemessen.set(neu);
        }
    });
    let zeigt = Memo::new(move |_| gemessen.get().is_some());
    // Die Hand kommt von der Seite hereingeflogen.
    let da = RwSignal::new(false);
    let timer = wecker();
    Effect::new(move |_| {
        if hand.get() && zeigt.get() {
            timer.stelle(60, move || da.set(true));
        } else {
            timer.halt();
            da.set(false);
        }
    });
    let r = move || gemessen.get().unwrap_or(Rahmen { left: 0.0, top: 0.0, width: 0.0, height: 0.0 });

    let hand_stil = move || {
        let r = r();
        // Fingerspitze der Hand liegt bei (26, 3) im Hand-Element.
        let spitze = if am_rand { r.height - 14.0 } else { r.height * 0.65 };
        let (mut x, mut y) = (r.left + r.width / 2.0 - 26.0, r.top + spitze - 3.0);
        if !da.get() {
            x = (x + 260.0).min(fenstermass(window().inner_width()) - 100.0);
            y = (y + 200.0).min(fenstermass(window().inner_height()) - 20.0);
        }
        format!("transform:translate({x}px, {y}px)")
    };
    let glanz = move || {
        let r = r();
        format!("left:{}px;top:{}px;width:{}px;height:{}px", r.left - 4.0, r.top - 4.0, r.width + 8.0, r.height + 8.0)
    };

    move || {
        zeigt.get().then(|| {
            view! {
                <div class="pw-glow" style=glanz />
                {move || {
                    hand.get()
                        .then(|| {
                            view! {
                                <div class="pw-hand" style=hand_stil>
                                    {(!am_rand).then(|| view! { <div class="pw-thread" /> })}
                                    <div class="pw-hand-inner">
                                        <svg
                                            width="90"
                                            height="120"
                                            viewBox="0 0 90 120"
                                            aria-hidden="true"
                                            inner_html=HAND
                                        />
                                    </div>
                                </div>
                            }
                        })
                }}
            }
        })
    }
}
