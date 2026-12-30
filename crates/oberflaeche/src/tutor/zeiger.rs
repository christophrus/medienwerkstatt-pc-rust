//! Wer schon vor der Freigabe auf das Richtige zeigt, soll nicht noch einmal neu ansetzen müssen.
//! Verschwindet die Sperre unter der ruhenden Maus, meldet der Browser „Zeiger ist jetzt darüber“ sofort oder gar
//! nicht. Beides passt nicht: Erst soll man kurz sehen, dass man dran ist. Darum melden wir es selbst.

use std::cell::Cell;

use leptos::prelude::*;
use web_sys::{Element, MouseEvent, MouseEventInit, PointerEvent, PointerEventInit};

use crate::helfer::lausche;

thread_local! {
    static ORT: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
    /// Gerade freigegeben: Was die ruhende Maus auslöst, zählt noch nicht.
    static ZURUECK: Cell<bool> = const { Cell::new(false) };
}

/// Merkt sich ab jetzt, wo die Maus ist. Einmal beim Programmstart aufrufen.
pub fn starte() {
    std::mem::forget(lausche(&document(), "pointermove", true, |e: PointerEvent| {
        ORT.set((e.pointer_type() != "touch").then(|| (e.client_x(), e.client_y())));
    }));
    if let Some(alles) = document().document_element() {
        std::mem::forget(lausche(&alles, "pointerleave", false, |_: PointerEvent| ORT.set(None)));
    }
    for name in ["pointerenter", "mouseenter"] {
        std::mem::forget(lausche(&window(), name, true, |e: MouseEvent| {
            if ZURUECK.get() && e.is_trusted() && ORT.get() == Some((e.client_x(), e.client_y())) {
                e.stop_immediate_propagation();
            }
        }));
    }
}

/// Bis zum Nachholen zählt die ruhende Maus nicht.
pub fn halte_zurueck(ja: bool) {
    ZURUECK.set(ja);
}

/// Meldet dem Element unter der Maus (innerhalb von `bereich`) und allen darum herum, dass auf sie gezeigt wird.
pub fn nachholen(bereich: &Element) {
    halte_zurueck(false);
    let Some((x, y)) = ORT.get() else { return };
    let unter_maus = document().element_from_point(x as f32, y as f32);
    let mut kette = vec![];
    let mut el = unter_maus.filter(|el| bereich.contains(Some(el)));
    while let Some(e) = el.filter(|e| e != bereich) {
        el = e.parent_element();
        kette.push(e);
    }
    // Von außen nach innen, wie im Browser. Diese Ereignisse steigen nicht auf.
    for el in kette.iter().rev() {
        let p = PointerEventInit::new();
        p.set_client_x(x);
        p.set_client_y(y);
        p.set_pointer_type("mouse");
        p.set_is_primary(true);
        let m = MouseEventInit::new();
        m.set_client_x(x);
        m.set_client_y(y);
        if let Ok(e) = PointerEvent::new_with_event_init_dict("pointerenter", &p) {
            let _ = el.dispatch_event(&e);
        }
        if let Ok(e) = MouseEvent::new_with_mouse_event_init_dict("mouseenter", &m) {
            let _ = el.dispatch_event(&e);
        }
    }
}
