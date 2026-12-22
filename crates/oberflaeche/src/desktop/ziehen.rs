//! Ziehen im Explorer: Dateien auf einen Ordner ziehen (verschieben) und mit einem Rahmen mehrere markieren.
//! Ablegen kann man überall, wo data-ablage=<Ordner-Id> steht (Ordner, Seitenleiste, Papierkorb auf dem Desktop).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use leptos::html::Div;
use leptos::prelude::*;
use pw_kern::store::{self, mit};
use pw_kern::typen::root;
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent, MouseEvent, Node, PointerEvent};

use crate::helfer::{Lauscher, lausche, trifft};

/// Erst ab so viel Bewegung ist es ein Ziehen. So bleibt ein etwas zittriger Klick ein Klick.
const AB_PX: f64 = 10.0;

#[derive(Clone, PartialEq)]
pub struct Zug {
    pub ids: Vec<String>,
    pub x: i32,
    pub y: i32,
    pub ziel: Option<String>,
}

#[derive(Clone, PartialEq)]
pub struct Markierrahmen {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub ids: Vec<String>,
}

/// Nach dem Ziehen meldet der Browser noch einen Klick. Der soll nichts auswählen oder öffnen.
fn schlucke_klick() {
    let l = lausche(&window(), "click", true, |e: MouseEvent| {
        e.stop_propagation();
        e.prevent_default();
    });
    set_timeout(move || drop(l), Duration::ZERO);
}

fn unter(e: &PointerEvent) -> Option<Element> {
    document().element_from_point(e.client_x() as f32, e.client_y() as f32)
}

#[derive(Clone, Copy)]
pub struct Ziehen {
    pub zug: RwSignal<Option<Zug>>,
    pub rahmen: RwSignal<Option<Markierrahmen>>,
    inhalt: NodeRef<Div>,
    hoerer: StoredValue<Vec<Lauscher>, LocalStorage>,
}

impl Ziehen {
    pub fn neu(inhalt: NodeRef<Div>) -> Self {
        Self { zug: RwSignal::new(None), rahmen: RwSignal::new(None), inhalt, hoerer: StoredValue::new_local(vec![]) }
    }

    /// Bewegen und Loslassen gelten überall, auch außerhalb des Fensters. Escape bricht ab (`los(None)`).
    fn verfolge(self, bewegt: impl FnMut(PointerEvent) + 'static, los: impl FnOnce(Option<PointerEvent>) + 'static) {
        let los = Rc::new(RefCell::new(Some(los)));
        let ende = move |e: Option<PointerEvent>| {
            let f = los.borrow_mut().take();
            if let Some(f) = f {
                drop(self.hoerer.try_update_value(std::mem::take));
                f(e);
            }
        };
        let (hoch, ab, taste) = (ende.clone(), ende.clone(), ende);
        let w = window();
        self.hoerer.set_value(vec![
            lausche(&w, "pointermove", false, bewegt),
            lausche(&w, "pointerup", false, move |e| hoch(Some(e))),
            lausche(&w, "pointercancel", false, move |_: PointerEvent| ab(None)),
            lausche(&w, "keydown", false, move |e: KeyboardEvent| {
                if e.key() == "Escape" {
                    e.prevent_default();
                    taste(None);
                }
            }),
        ]);
    }

    /// Maustaste auf einem Element gedrückt
    pub fn element_runter(self, e: &PointerEvent, id: String) {
        let geht = mit(|s| s.explorer.location != root::TRASH && s.renaming_id.is_none());
        if e.button() != 0 || !geht {
            return;
        }
        let selbst = e.current_target();
        let (x0, y0) = (f64::from(e.client_x()), f64::from(e.client_y()));
        let aktiv = Rc::new(RefCell::new(None::<Zug>));
        let aktiv2 = aktiv.clone();
        self.verfolge(
            move |e| {
                if aktiv.borrow().is_none() {
                    if (f64::from(e.client_x()) - x0).hypot(f64::from(e.client_y()) - y0) < AB_PX {
                        return;
                    }
                    if !mit(|s| s.selected_ids.contains(&id)) {
                        store::select(Some(&id));
                    }
                    store::zug_daneben(false);
                }
                let ablage = unter(&e)
                    .and_then(|el| el.closest("[data-ablage]").ok().flatten())
                    .and_then(|el| el.get_attribute("data-ablage"));
                let (ids, ziel) = mit(|s| {
                    let ids = s.selected_ids.clone();
                    let ziel = ablage.filter(|z| s.kann_ablegen(&ids, z));
                    (ids, ziel)
                });
                let zug = Zug { ids, x: e.client_x(), y: e.client_y(), ziel };
                aktiv.replace(Some(zug.clone()));
                self.zug.set(Some(zug));
            },
            move |e| {
                self.zug.set(None);
                let Some(zug) = aktiv2.take() else { return };
                // Auf sich selbst losgelassen: Das war nur ein verwackelter Klick
                let selbst = selbst.as_ref().map(|s| s.unchecked_ref::<Node>());
                if e.as_ref().is_some_and(|e| selbst.is_some_and(|s| s.contains(unter(e).as_deref()))) {
                    return;
                }
                schlucke_klick();
                match zug.ziel {
                    Some(ziel) if e.is_some() => store::verschiebe(&zug.ids, &ziel),
                    _ => store::zug_daneben(true),
                }
            },
        );
    }

    /// Maustaste auf der freien Fläche gedrückt: Rahmen aufziehen
    pub fn flaeche_runter(self, e: &PointerEvent) {
        let Some(el) = self.inhalt.get_untracked() else { return };
        if e.button() != 0 || mit(|s| s.renaming_id.is_some()) || trifft(e, ".w11-item") {
            return;
        }
        let (r, x, y) = (el.get_bounding_client_rect(), f64::from(e.client_x()), f64::from(e.client_y()));
        if x - r.left() > el.client_width().into() || y - r.top() > el.client_height().into() {
            return; // Rollbalken
        }
        let x0 = x - r.left() + f64::from(el.scroll_left());
        let y0 = y - r.top() + f64::from(el.scroll_top());
        let aktiv = Rc::new(RefCell::new(None::<Markierrahmen>));
        let aktiv2 = aktiv.clone();
        self.verfolge(
            move |e| {
                let r = el.get_bounding_client_rect();
                let (rollen_x, rollen_y) = (f64::from(el.scroll_left()), f64::from(el.scroll_top()));
                let x = (f64::from(e.client_x()) - r.left()).min(el.client_width().into()).max(0.0) + rollen_x;
                let y = (f64::from(e.client_y()) - r.top()).min(el.client_height().into()).max(0.0) + rollen_y;
                if aktiv.borrow().is_none() {
                    if (x - x0).hypot(y - y0) < AB_PX {
                        return;
                    }
                    store::zug_daneben(false);
                }
                let (left, top) = (x.min(x0), y.min(y0));
                let (width, height) = ((x - x0).abs(), (y - y0).abs());
                let mut ids = vec![];
                if let Ok(alle) = el.query_selector_all("[data-id]") {
                    for it in (0..alle.length()).filter_map(|i| alle.item(i)) {
                        let it: Element = it.unchecked_into();
                        let b = it.get_bounding_client_rect();
                        let l = b.left() - r.left() + rollen_x;
                        let t = b.top() - r.top() + rollen_y;
                        if l < left + width && l + b.width() > left && t < top + height && t + b.height() > top {
                            ids.extend(it.get_attribute("data-id"));
                        }
                    }
                }
                let neu = Markierrahmen { left, top, width, height, ids };
                aktiv.replace(Some(neu.clone()));
                self.rahmen.set(Some(neu));
            },
            move |e| {
                self.rahmen.set(None);
                let Some(rahmen) = aktiv2.take() else { return };
                schlucke_klick();
                // Erst beim Loslassen gilt die Auswahl. Sonst ginge die Anleitung mitten im Ziehen weiter.
                if e.is_some() {
                    store::select_many(rahmen.ids);
                }
            },
        );
    }
}
