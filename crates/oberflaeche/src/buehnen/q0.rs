//! Quest 0: Zeiger bewegen, zeigen, klicken

use std::cell::Cell;

use leptos::prelude::*;
use pw_kern::store::emit;
use pw_kern::typen::{Ereignis, EreignisTyp};
use wasm_bindgen::JsCast;
use web_sys::{Element, PointerEvent};

use super::zeige_bild::{BLUME, HAUS, KATZE, SONNE, ZeigeBild};
use crate::helfer::{geteilt, jetzt, wecker};

/// Zufallszahl von 0 bis unter `n`
fn zufall(n: usize) -> usize {
    (js_sys::Math::random() * n as f64) as usize
}

// ======================================================================
// Zeiger: Ein dunkler Ausstellungsraum, der Zeiger macht Licht.
// Fortschritt = Anzahl aufgehellter Kacheln (von 40). Ab 32 geht das ganze Licht an.
// ======================================================================

const SPALTEN: usize = 8;
const ZEILEN: usize = 5;
const GENUG: usize = 32;
const STERNE: [(u8, u8); 14] = [
    (8, 14), (22, 40), (35, 12), (47, 58), (60, 22), (73, 46), (88, 16), (15, 76), (40, 84), (66, 78), (90, 70),
    (52, 36), (28, 62), (80, 88),
];

#[component]
pub fn Zeiger() -> impl IntoView {
    let gesehen = RwSignal::new([false; SPALTEN * ZEILEN]);
    let pos = RwSignal::new(None::<(f64, f64)>);
    let zuletzt = geteilt(Cell::new(0.0));

    let bewegt = move |e: PointerEvent| {
        // höchstens etwa viermal pro Sekunde melden
        if jetzt() - zuletzt.get() > 250.0 {
            zuletzt.set(jetzt());
            emit(Ereignis::neu(EreignisTyp::ZeigerBewegt));
        }
        let Some(flaeche) = e.current_target() else { return };
        let r = flaeche.unchecked_ref::<Element>().get_bounding_client_rect();
        let x = (f64::from(e.client_x()) - r.left()) / r.width();
        let y = (f64::from(e.client_y()) - r.top()) / r.height();
        pos.set(Some((x * 100.0, y * 100.0)));
        let feld = |anteil: f64, n: usize| ((anteil * n as f64).max(0.0) as usize).min(n - 1);
        let (cx, cy) = (feld(x, SPALTEN), feld(y, ZEILEN));
        let mut neu = gesehen.get_untracked();
        for zy in 0..ZEILEN {
            for zx in 0..SPALTEN {
                neu[zy * SPALTEN + zx] |= zx.abs_diff(cx) + zy.abs_diff(cy) <= 1;
            }
        }
        if neu != gesehen.get_untracked() {
            gesehen.set(neu);
            emit(Ereignis::fortschritt(neu.iter().filter(|x| **x).count()));
        }
    };
    let alles = move || gesehen.with(|g| g.iter().filter(|x| **x).count() >= GENUG);

    view! {
        <div class="bn-stage bn-zeiger" on:pointermove=bewegt>
            <div class="bn-raum" data-tutor="flaeche">
                <div class="bn-raum-wand">
                    <span class="bn-rahmen" style="left:12%;top:16%">"🖼️"</span>
                    <span class="bn-rahmen" style="left:44%;top:10%">"🌻"</span>
                    <span class="bn-rahmen" style="left:74%;top:18%">"🖼️"</span>
                </div>
                <div class="bn-raum-boden" />
                {STERNE
                    .into_iter()
                    .enumerate()
                    .map(|(i, (x, y))| {
                        let warte = (i % 5) as f64 * 0.7;
                        view! {
                            <span class="bn-stern" style=format!("left:{x}%;top:{y}%;animation-delay:{warte}s")>
                                "✨"
                            </span>
                        }
                    })
                    .collect_view()}
            </div>
            <div class=move || if alles() { "bn-nebel bn-nebel-weg" } else { "bn-nebel" } aria-hidden="true">
                {(0..SPALTEN * ZEILEN)
                    .map(|i| {
                        view! {
                            <div class=move || {
                                if gesehen.with(|g| g[i]) { "bn-nebel-kachel bn-weg" } else { "bn-nebel-kachel" }
                            } />
                        }
                    })
                    .collect_view()}
            </div>
            {move || {
                pos.get().map(|(x, y)| view! { <div class="bn-leuchten" style=format!("left:{x}%;top:{y}%") /> })
            }}
        </div>
    }
}

// ======================================================================
// Zeigen: Vier große Bilder wackeln, leuchten und lachen, wenn man auf sie zeigt.
// gezeigt {name: sonne|blume|haus|katze}; Fortschritt = Anzahl Bilder mit Stern.
// Nur das Bild, das gerade dran ist, reagiert (Reihenfolge wie die Schritte der Lektion q0-zeigen).
// ======================================================================

const BILDER: [(&str, &str, &str, ZeigeBild); 4] = [
    ("sonne", "Sonne", "#ffe9a8", SONNE),
    ("blume", "Blume", "#ffd3e0", BLUME),
    ("haus", "Haus", "#cfe7ff", HAUS),
    ("katze", "Katze", "#d8f0d0", KATZE),
];

/// Welche Bilder nacheinander gesucht werden – passt zu den Schritten der Lektion.
const REIHENFOLGE: [&[&str]; 3] = [&["sonne"], &["blume"], &["haus", "katze"]];

#[component]
pub fn Zeigen() -> impl IntoView {
    let gesehen = RwSignal::new(Vec::<&'static str>::new());
    let wackel = RwSignal::new(None::<&'static str>);
    let timer = wecker();

    let gezeigt = move |id: &'static str| {
        let mut liste = gesehen.get_untracked();
        // Schon gefunden, z. B. in der „Gut gemacht!“-Pause: noch einmal melden, sonst käme die Anleitung nicht weiter.
        if liste.contains(&id) {
            return emit(Ereignis::gezeigt(id));
        }
        // Andere Bilder bleiben still: Es gibt nur für das gesuchte Bild Wackeln und Stern.
        let gesucht = REIHENFOLGE.iter().find(|g| g.iter().any(|x| !liste.contains(x)));
        if !gesucht.is_some_and(|g| g.contains(&id)) {
            return;
        }
        liste.push(id);
        wackel.set(Some(id));
        timer.stelle(1100, move || wackel.set(None));
        let n = liste.len();
        gesehen.set(liste);
        emit(Ereignis::gezeigt(id));
        emit(Ereignis::fortschritt(n));
    };

    view! {
        <div class="bn-stage bn-zeigen">
            <div class="bn-bilder">
                {BILDER
                    .map(|(id, name, farbe, bild)| {
                        let gezeigt = gezeigt.clone();
                        let froh = Memo::new(move |_| gesehen.with(|g| g.contains(&id)));
                        view! {
                            <div
                                class=move || {
                                    if wackel.get() == Some(id) { "bn-bild bn-wackelt" } else { "bn-bild" }
                                }
                                style=format!("background:{farbe}")
                                data-tutor=format!("bild:{id}")
                                on:pointerenter=move |_| gezeigt(id)
                            >
                                <svg
                                    class="bn-bild-zeichnung"
                                    viewBox="0 0 120 120"
                                    aria-hidden="true"
                                    inner_html=move || if froh.get() { bild.froh } else { bild.still }
                                />
                                <span class="bn-bild-label">{name}</span>
                                {move || froh.get().then(|| view! { <span class="bn-bild-stern">"⭐"</span> })}
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

// ======================================================================
// Klicken: Ballons anklicken. 8 Ballons: 3 sehr groß, 3 mittel, 2 kleiner.
// geklickt {name:'ballon'}; Fortschritt = Anzahl geplatzter Ballons.
// ======================================================================

const GROESSEN: [u8; 8] = [30, 30, 30, 21, 21, 21, 14, 14];
const FARBEN: [&str; 6] = ["#ff9eb5", "#ffd166", "#8fd3f4", "#a8e6a3", "#c9b6f2", "#ffb48a"];
const PLAETZE: [(u8, u8); 6] = [(22, 38), (50, 26), (78, 38), (30, 66), (62, 60), (78, 74)];

#[derive(Clone, Copy)]
struct Ballon {
    /// laufende Nummer; daraus ergeben sich Größe und Farbe
    nr: usize,
    platz: usize,
}

impl Ballon {
    fn farbe(self) -> &'static str {
        FARBEN[self.nr % FARBEN.len()]
    }
}

/// Der nächste Ballon auf einem freien Platz, solange noch welche übrig sind
fn dazu(liste: &mut Vec<Ballon>, gestartet: &Cell<usize>) {
    let nr = gestartet.get();
    if nr < GROESSEN.len() {
        let frei: Vec<_> = (0..PLAETZE.len()).filter(|i| liste.iter().all(|b| b.platz != *i)).collect();
        liste.push(Ballon { nr, platz: frei[zufall(frei.len())] });
        gestartet.set(nr + 1);
    }
}

#[component]
pub fn Klicken() -> impl IntoView {
    let gestartet = geteilt(Cell::new(0));
    let geplatzt = geteilt(Cell::new(0));
    let mut anfang = vec![];
    dazu(&mut anfang, &gestartet);
    dazu(&mut anfang, &gestartet);
    let ballons = RwSignal::new(anfang);
    let konfetti = RwSignal::new(Vec::<Ballon>::new());

    let platzen = move |b: Ballon| {
        ballons.update(|l| l.retain(|x| x.nr != b.nr));
        konfetti.update(|l| l.push(b));
        geplatzt.set(geplatzt.get() + 1);
        emit(Ereignis::mit_name(EreignisTyp::Geklickt, "ballon"));
        emit(Ereignis::fortschritt(geplatzt.get()));
        // Ist die Übung inzwischen zu Ende, laufen die beiden ins Leere.
        let gestartet = gestartet.clone();
        set_timeout(
            move || {
                ballons.try_update(|l| dazu(l, &gestartet));
            },
            std::time::Duration::from_millis(900),
        );
        set_timeout(
            move || {
                konfetti.try_update(|l| l.retain(|x| x.nr != b.nr));
            },
            std::time::Duration::from_millis(2200),
        );
    };

    let ballon = move |b: Ballon| {
        let platzen = platzen.clone();
        let (x, y) = PLAETZE[b.platz];
        view! {
            <button
                type="button"
                class="bn-ballon"
                data-tutor="ballon"
                tabindex="-1"
                style=format!("left:{x}%;top:{y}%;--b:{}cqmin;--f:{}", GROESSEN[b.nr], b.farbe())
                on:click=move |_| platzen(b)
            >
                <span class="bn-ballon-koerper" />
            </button>
        }
    };
    let wolke = |b: Ballon| {
        let (x, y) = PLAETZE[b.platz];
        let schnipsel = (0..12).map(|i| {
            let farbe = if i % 2 == 1 { b.farbe() } else { FARBEN[(i + b.nr + 1) % FARBEN.len()] };
            view! { <i style=format!("--a:{}deg;--d:{}%;background:{farbe}", i * 30, 400 + (i % 3) * 200) /> }
        });
        view! {
            <div class="bn-konfetti" style=format!("left:{x}%;top:{y}%")>
                {schnipsel.collect_view()}
            </div>
        }
    };

    view! {
        <div class="bn-stage bn-klicken">
            <div class="bn-wolke" style="top:8%;animation-duration:90s">"☁️"</div>
            <div class="bn-wolke" style="top:22%;animation-duration:130s;animation-delay:-50s">"☁️"</div>
            <div class="bn-huegel" />
            <For each=move || ballons.get() key=|b| b.nr children=ballon />
            <For each=move || konfetti.get() key=|b| b.nr children=wolke />
        </div>
    }
}
