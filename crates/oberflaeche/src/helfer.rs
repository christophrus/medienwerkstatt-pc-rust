//! Kleine Helfer für die Oberfläche: Zeitgeber, Ereignis-Hörer, Doppelklick, Neuaufbau.
//! Alles, was hier entsteht, räumt sich mit der Komponente auf, in der es angelegt wurde.

use std::cell::{Cell, RefCell};
use std::hash::Hash;
use std::rc::Rc;
use std::time::Duration;

use leptos::html::ElementType;
use leptos::prelude::*;
use pw_kern::store::mit;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;
use web_sys::{Element, Event, EventTarget, HtmlElement, MouseEvent};

/// Gemeinsam benutzter Wert ohne Threads (die Oberfläche hat nur einen).
pub type Geteilt<T> = SendWrapper<Rc<T>>;

pub fn geteilt<T>(wert: T) -> Geteilt<T> {
    SendWrapper::new(Rc::new(wert))
}

pub fn jetzt() -> f64 {
    window().performance().map_or_else(js_sys::Date::now, |p| p.now())
}

// ---------- Zeitgeber ----------

/// Ein Zeitgeber, der höchstens einmal gestellt ist. Neu stellen ersetzt den alten.
#[derive(Default)]
pub struct Wecker {
    griff: Cell<Option<TimeoutHandle>>,
    abgebaut: Cell<bool>,
}

impl Wecker {
    pub fn stelle(&self, ms: u32, f: impl FnOnce() + 'static) {
        self.halt();
        if !self.abgebaut.get() {
            self.griff.set(set_timeout_with_handle(f, Duration::from_millis(ms.into())).ok());
        }
    }
    pub fn halt(&self) {
        if let Some(g) = self.griff.take() {
            g.clear();
        }
    }
}

/// Zeitgeber, der mit der Komponente endet
pub fn wecker() -> Geteilt<Wecker> {
    let w = geteilt(Wecker::default());
    let w2 = w.clone();
    on_cleanup(move || {
        w2.halt();
        w2.abgebaut.set(true);
    });
    w
}

/// Ruft `f` regelmäßig auf, solange die Komponente da ist.
pub fn alle_ms(ms: u64, f: impl Fn() + 'static) {
    if let Ok(g) = set_interval_with_handle(f, Duration::from_millis(ms)) {
        on_cleanup(move || g.clear());
    }
}

// ---------- Ereignis-Hörer ----------

/// Hört auf ein Ereignis, bis er weggeworfen wird.
pub struct Lauscher {
    ziel: EventTarget,
    name: &'static str,
    capture: bool,
    f: Closure<dyn FnMut(Event)>,
}

impl Drop for Lauscher {
    fn drop(&mut self) {
        let f = self.f.as_ref().unchecked_ref();
        let _ = self.ziel.remove_event_listener_with_callback_and_bool(self.name, f, self.capture);
    }
}

/// `capture`: vor allen anderen drankommen
pub fn lausche<E: JsCast>(
    ziel: &EventTarget,
    name: &'static str,
    capture: bool,
    mut f: impl FnMut(E) + 'static,
) -> Lauscher {
    let f = Closure::<dyn FnMut(Event)>::new(move |e: Event| f(e.unchecked_into()));
    let _ = ziel.add_event_listener_with_callback_and_bool(name, f.as_ref().unchecked_ref(), capture);
    Lauscher { ziel: ziel.clone(), name, capture, f }
}

/// Wie [`lausche`], aber nur solange die Komponente da ist
pub fn lausche_hier<E: JsCast>(ziel: &EventTarget, name: &'static str, capture: bool, f: impl FnMut(E) + 'static) {
    let l = SendWrapper::new(lausche(ziel, name, capture, f));
    on_cleanup(move || drop(l));
}

/// Element, auf dem das Ereignis passiert ist
pub fn ziel_element(e: &Event) -> Option<Element> {
    e.target()?.dyn_into().ok()
}

/// Liegt das Ereignis in einem Element, auf das der Selektor passt?
pub fn trifft(e: &Event, selektor: &str) -> bool {
    ziel_element(e).is_some_and(|z| z.closest(selektor).ok().flatten().is_some())
}

pub fn ist_eingabefeld(e: &Event) -> bool {
    trifft(e, "input, textarea, [contenteditable]")
}

// ---------- Aufbau ----------

/// Baut den Inhalt ganz neu auf, sobald sich der Schlüssel ändert (Animationen und Eingaben beginnen von vorn).
pub fn frisch<K, V>(
    schluessel: impl Fn() -> K + Send + 'static,
    bau: impl Fn(K) -> V + Send + Clone + 'static,
) -> impl IntoView
where
    K: Clone + Eq + Hash + Send + 'static,
    V: IntoView + 'static,
{
    view! { <For each=move || [schluessel()] key=|k| k.clone() children=bau /> }
}

/// Setzt den Cursor hinein, sobald das Element da ist.
pub fn fokus_am_anfang<E>(r: NodeRef<E>)
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    Effect::new(move |_| {
        if let Some(el) = r.get() {
            let _ = el.unchecked_ref::<HtmlElement>().focus();
        }
    });
}

// ---------- Doppelklick ----------

/// Erlaubte Mausbewegung zwischen zwei Klicks (Pixel) – großzügig für unruhige Hände
const TOLERANZ: f64 = 14.0;

/// Eigene Doppelklick-Erkennung mit einstellbarem Zeitfenster
#[derive(Default)]
pub struct Klicks(RefCell<Option<(String, f64, f64, f64)>>);

impl Klicks {
    /// Bei jedem Linksklick aufrufen. `true`: Das war der zweite Klick auf dasselbe Ziel, schnell genug.
    pub fn doppelt(&self, ziel: &str, e: &MouseEvent) -> bool {
        let (t, x, y) = (jetzt(), f64::from(e.client_x()), f64::from(e.client_y()));
        let ms = f64::from(mit(|s| s.settings.doppelklick_ms));
        let vorher = self.0.take();
        if vorher.is_some_and(|(z, t0, x0, y0)| z == ziel && t - t0 <= ms && (x - x0).hypot(y - y0) <= TOLERANZ) {
            return true;
        }
        self.0.replace(Some((ziel.into(), t, x, y)));
        false
    }
}
