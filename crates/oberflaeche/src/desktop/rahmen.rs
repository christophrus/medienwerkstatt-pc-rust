//! Gemeinsamer Fensterrahmen: Titelleiste mit Minimieren / Maximieren / Schließen,
//! Verschieben per Ziehen, Stapelreihenfolge per Klick.

use leptos::html::Div;
use leptos::prelude::*;
use pw_kern::store;
use pw_kern::typen::Rechteck;
use wasm_bindgen::JsCast;
use web_sys::{Element, PointerEvent};

use super::symbole as s;
use crate::helfer::trifft;
use crate::zustand::waehle;

/// Ab dieser Strecke (px) gilt Ziehen als „verschoben“.
const MIN_BEWEGUNG: f64 = 8.0;
const TASKLEISTE: f64 = 52.0;

#[derive(Clone, Copy)]
struct Zug {
    maus: (f64, f64),
    start: Rechteck,
    /// Größe des Desktops
    platz: (f64, f64),
    bewegt: bool,
}

fn maus(e: &PointerEvent) -> (f64, f64) {
    (e.client_x().into(), e.client_y().into())
}

#[component]
pub fn Fensterrahmen(
    name: &'static str,
    #[prop(into)] titel: Signal<String>,
    /// Zusätzliche CSS-Klasse für den Standardplatz (Größe/Position) des Programms
    klasse: &'static str,
    #[prop(into)] symbol: ViewFn,
    children: Children,
) -> impl IntoView {
    let f = waehle(move |s| s.fenster.get(name).cloned().unwrap_or_default());
    let ebene = waehle(move |s| s.fenster_stapel.iter().position(|x| x == name).unwrap_or(0));
    let aktiv = waehle(move |s| s.aktives_fenster() == Some(name));
    let maximiert = Memo::new(move |_| f.with(|f| f.maximiert));
    let rahmen = NodeRef::<Div>::new();
    let zug = StoredValue::new(None::<Zug>);

    let runter = move |e: PointerEvent| {
        if e.button() != 0 || maximiert.get_untracked() || trifft(&e, "button") {
            return;
        }
        let Some(el) = rahmen.get_untracked() else { return };
        let Some(platz) = el.parent_element() else { return };
        let (r, h) = (el.get_bounding_client_rect(), platz.get_bounding_client_rect());
        zug.set_value(Some(Zug {
            maus: maus(&e),
            start: Rechteck { x: r.left() - h.left(), y: r.top() - h.top(), w: r.width(), h: r.height() },
            platz: (h.width(), h.height()),
            bewegt: false,
        }));
        if let Some(t) = e.current_target() {
            let _ = t.unchecked_ref::<Element>().set_pointer_capture(e.pointer_id());
        }
    };
    let bewegt = move |e: PointerEvent| {
        let Some(mut d) = zug.get_value() else { return };
        let (x, y) = maus(&e);
        let (dx, dy) = (x - d.maus.0, y - d.maus.1);
        if !d.bewegt && dx.hypot(dy) < MIN_BEWEGUNG {
            return;
        }
        d.bewegt = true;
        zug.set_value(Some(d));
        // im Desktop-Bereich (über der Taskleiste) halten
        let max_x = (d.platz.0 - d.start.w).max(0.0);
        let max_y = (d.platz.1 - TASKLEISTE - d.start.h).max(0.0);
        let r = Rechteck { x: (d.start.x + dx).clamp(0.0, max_x), y: (d.start.y + dy).clamp(0.0, max_y), ..d.start };
        store::set_window_rect(name, r);
    };
    let hoch = move |_: PointerEvent| {
        if zug.try_update_value(Option::take).flatten().is_some_and(|d| d.bewegt) {
            store::window_moved(name);
        }
    };

    let stil = move || {
        let mut stil = format!("z-index:{};", 10 + ebene.get());
        f.with(|f| {
            if f.minimiert {
                stil += "display:none;";
            }
            if let (Some(r), false) = (f.rect, f.maximiert) {
                stil += &format!(
                    "left:{}px;top:{}px;width:{}px;height:{}px;right:auto;bottom:auto;",
                    r.x, r.y, r.w, r.h
                );
            }
        });
        stil
    };
    let klassen = move || {
        format!(
            "w11-window {klasse}{}{}",
            if maximiert.get() { " w11-window--max" } else { "" },
            if aktiv.get() { " w11-window--active" } else { "" },
        )
    };
    let max_text = move || if maximiert.get() { "Verkleinern" } else { "Maximieren" };

    view! {
        <div
            node_ref=rahmen
            class=klassen
            style=stil
            role="dialog"
            aria-label=move || titel.get()
            data-tutor=format!("fenster:{name}")
            on:pointerdown:capture=move |_| store::activate_window(name)
            on:contextmenu=|e| {
                e.prevent_default();
                e.stop_propagation();
            }
        >
            <div
                class="w11-titlebar"
                data-tutor=format!("titelleiste:{name}")
                on:pointerdown=runter
                on:pointermove=bewegt
                on:pointerup=hoch
                on:pointercancel=hoch
            >
                <span class="w11-titlebar-icon">{move || symbol.run()}</span>
                <span class="w11-titlebar-text">{move || titel.get()}</span>
                <div class="w11-titlebar-buttons">
                    <button
                        type="button"
                        class="w11-winbtn"
                        title="Minimieren"
                        aria-label="Minimieren"
                        data-tutor=format!("fenster-minimieren:{name}")
                        on:click=move |_| store::minimize_window(name)
                    >
                        {s::MINIMIZE.bild(16)}
                    </button>
                    <button
                        type="button"
                        class="w11-winbtn"
                        title=max_text
                        aria-label=max_text
                        data-tutor=format!("fenster-maximieren:{name}")
                        on:click=move |_| store::toggle_maximize(name)
                    >
                        {move || if maximiert.get() { s::RESTORE_WIN } else { s::MAXIMIZE }.bild(16)}
                    </button>
                    <button
                        type="button"
                        class="w11-winbtn w11-winbtn--close"
                        title="Schließen"
                        aria-label="Schließen"
                        data-tutor=format!("fenster-schliessen:{name}")
                        on:click=move |_| store::close_program(name)
                    >
                        {(name == "Explorer").then(|| view! { <span class="w11-alias" data-tutor="explorer-schliessen" /> })}
                        {s::CLOSE.bild(16)}
                    </button>
                </div>
            </div>
            {children()}
        </div>
    }
}
