//! Quest 1: Doppelklick, Rechtsklick, Ziehen, Mausrad

use std::cell::{Cell, RefCell};

use leptos::html::Div;
use leptos::prelude::*;
use pw_kern::store::{emit, mit};
use pw_kern::typen::{Ereignis, EreignisTyp};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, MouseEvent, PointerEvent, ScrollBehavior, ScrollToOptions};

use crate::helfer::{geteilt, jetzt, trifft, wecker};

fn geklickt(name: &str) {
    emit(Ereignis::mit_name(EreignisTyp::Geklickt, name));
}

// ======================================================================
// Doppelklick: Geschenkpakete in Klaus' Kiste.
// geklickt {name:'paket'} (jeder Einfachklick), doppelgeklickt {name:'paket'} (öffnet),
// Fortschritt = Anzahl geöffneter Pakete (von 4).
// ======================================================================

/// Inhalt, Farbe, Farbe des Bands
const PAKETE: [(&str, &str, &str); 4] = [
    ("🖼️", "#f7a8b8", "#fff3b0"),
    ("🌻", "#9fd3f5", "#ffe0e8"),
    ("📷", "#b9e3a5", "#fff3b0"),
    ("🎈", "#d3c0f5", "#ffe0e8"),
];

#[component]
pub fn Doppelklick() -> impl IntoView {
    let offen = RwSignal::new([false; PAKETE.len()]);
    // Bei welchem Paket war der zweite Klick zu spät?
    let hinweis = RwSignal::new(None::<usize>);
    let letzter = geteilt(Cell::new(None::<(usize, f64)>));
    let (warte, hinweis_weg) = (wecker(), wecker());

    let klick = move |i: usize| {
        let ms = mit(|s| s.settings.doppelklick_ms);
        if letzter.replace(None).is_some_and(|(j, t)| i == j && jetzt() - t <= f64::from(ms)) {
            warte.halt();
            if !offen.get_untracked()[i] {
                offen.update(|o| o[i] = true);
                hinweis.set(None);
                emit(Ereignis::mit_name(EreignisTyp::Doppelgeklickt, "paket"));
                emit(Ereignis::fortschritt(offen.get_untracked().iter().filter(|x| **x).count()));
            }
            return;
        }
        letzter.set(Some((i, jetzt())));
        geklickt("paket");
        // Kommt kein zweiter Klick mehr, gibt es einen freundlichen Hinweis.
        let (letzter, hinweis_weg) = (letzter.clone(), hinweis_weg.clone());
        warte.stelle(ms + 40, move || {
            letzter.set(None);
            if !offen.get_untracked()[i] {
                hinweis.set(Some(i));
                hinweis_weg.stelle(3200, move || hinweis.set(None));
            }
        });
    };

    view! {
        <div class="bn-stage bn-doppel">
            <div class="bn-kiste-bereich">
                <div class="bn-pakete">
                    {PAKETE
                        .into_iter()
                        .enumerate()
                        .map(|(i, (inhalt, farbe, band))| {
                            let klick = klick.clone();
                            let auf = Memo::new(move |_| offen.get()[i]);
                            let klasse = move || {
                                format!(
                                    "bn-paket{}{}",
                                    if auf.get() { " bn-paket-auf" } else { "" },
                                    if hinweis.get() == Some(i) { " bn-wackelt" } else { "" },
                                )
                            };
                            view! {
                                <div class="bn-paket-platz">
                                    <button
                                        type="button"
                                        tabindex="-1"
                                        class=klasse
                                        data-tutor=move || (!auf.get()).then_some("paket")
                                        style=format!("--p:{farbe};--band:{band}")
                                        on:click=move |_| klick(i)
                                    >
                                        {move || {
                                            if auf.get() {
                                                view! { <span class="bn-paket-inhalt">{inhalt}</span> }.into_any()
                                            } else {
                                                view! { <span class="bn-schleife">"🎀"</span> }.into_any()
                                            }
                                        }}
                                    </button>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                {move || {
                    hinweis
                        .get()
                        .map(|_| view! { <div class="bn-sprech">"Fast! Zweimal schnell hintereinander."</div> })
                }}
                <div class="bn-kiste">
                    <span class="bn-kiste-name">"Klaus’ Kiste"</span>
                </div>
            </div>
        </div>
    }
}

// ======================================================================
// Rechtsklick: Schwarz-Weiß-Bild ausmalen über das Rechtsklick-Menü.
// rechtsgeklickt {name:'flaeche'}, geklickt {name:'farbe'},
// Fortschritt = Anzahl verschiedener ausgemalter Flächen (von 6).
// ======================================================================

const FLAECHEN: [(&str, &str); 6] = [
    ("himmel", "M0 0H400V200H0Z"),
    ("wiese", "M0 200H400V280H0Z"),
    ("sonne", "M330 22a33 33 0 1 0 .1 0Z"),
    ("wand", "M110 120H260V220H110Z"),
    ("dach", "M92 125L185 52L278 125Z"),
    ("tuer", "M170 162H208V220H170Z"),
];
const FARBEN: [(&str, &str, &str); 6] = [
    ("rot", "Rot", "#f27a7a"),
    ("orange", "Orange", "#ffaa55"),
    ("gelb", "Gelb", "#ffe066"),
    ("gruen", "Grün", "#7fd07f"),
    ("blau", "Blau", "#6db6f0"),
    ("lila", "Lila", "#b99af0"),
];

#[component]
pub fn Rechtsklick() -> impl IntoView {
    let flaeche = NodeRef::<Div>::new();
    let farben = RwSignal::new([None::<&'static str>; FLAECHEN.len()]);
    // Nummer der Fläche und Platz des Menüs
    let menue = RwSignal::new(None::<(usize, f64, f64)>);

    let rechts = move |e: MouseEvent, nr: usize| {
        e.prevent_default();
        e.stop_propagation();
        let Some(el) = flaeche.get_untracked() else { return };
        let r = el.get_bounding_client_rect();
        let m = r.width().min(r.height());
        let x = (f64::from(e.client_x()) - r.left()).min(r.width() - m * 0.54 - 8.0).max(8.0);
        let y = (f64::from(e.client_y()) - r.top()).min(r.height() - m * 0.46 - 8.0).max(8.0);
        menue.set(Some((nr, x, y)));
        emit(Ereignis::mit_name(EreignisTyp::Rechtsgeklickt, "flaeche"));
    };
    let waehle = move |farbe: &'static str| {
        let Some((nr, ..)) = menue.get_untracked() else { return };
        farben.update(|f| f[nr] = Some(farbe));
        menue.set(None);
        geklickt("farbe");
        emit(Ereignis::fortschritt(farben.get_untracked().iter().flatten().count()));
    };

    view! {
        <div class="bn-stage bn-rechts">
            <div
                node_ref=flaeche
                class="bn-rechts-innen"
                on:contextmenu=|e| e.prevent_default()
                on:pointerdown=move |e| {
                    if menue.get_untracked().is_some() && !trifft(&e, ".bn-farbmenu") {
                        menue.set(None);
                    }
                }
            >
                <div class="bn-leinwand">
                    <svg viewBox="0 0 400 280" class="bn-malbild">
                        {FLAECHEN
                            .into_iter()
                            .enumerate()
                            .map(|(i, (id, d))| {
                                view! {
                                    <path
                                        d=d
                                        class="bn-flaeche"
                                        data-tutor=format!("flaeche:{id}")
                                        style=move || format!("fill:{}", farben.get()[i].unwrap_or("#fff"))
                                        on:contextmenu=move |e| rechts(e, i)
                                    />
                                }
                            })
                            .collect_view()}
                    </svg>
                </div>
                {move || {
                    menue
                        .get()
                        .map(|(_, x, y)| {
                            view! {
                                <div class="bn-farbmenu" style=format!("left:{x}px;top:{y}px")>
                                    <div class="bn-farbmenu-titel">"Such dir eine Farbe aus"</div>
                                    <div class="bn-farben">
                                        {FARBEN
                                            .map(|(id, name, farbe)| {
                                                view! {
                                                    <button
                                                        type="button"
                                                        tabindex="-1"
                                                        class="bn-farbe"
                                                        data-tutor=format!("farbe:{id}")
                                                        on:click=move |_| waehle(farbe)
                                                    >
                                                        <span style=format!("background:{farbe}") />
                                                        {name}
                                                    </button>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                        })
                }}
            </div>
        </div>
    }
}

// ======================================================================
// Ziehen: Fotos in die passende Kiste ziehen.
// geklickt {name:'foto'} (Foto angefasst), abgelegt {name:<Foto>, ziel:<Kiste>} (nur richtig),
// Fortschritt = Anzahl einsortierter Fotos (von 6).
// ======================================================================

/// Bild, Name, Nummer der richtigen Kiste
const FOTOS: [(&str, &str, usize); 6] = [
    ("🌻", "Sonnenblume", 0),
    ("🐶", "Hund", 1),
    ("🌷", "Tulpe", 0),
    ("🐱", "Katze", 1),
    ("🌹", "Rose", 0),
    ("🐰", "Hase", 1),
];
const KISTEN: [(&str, &str, &str); 2] = [("blumen", "Blumen", "🌸"), ("tiere", "Tiere", "🐾")];

#[component]
pub fn Ziehen() -> impl IntoView {
    let einsortiert = RwSignal::new(Vec::<usize>::new());
    // Nummer des Fotos und wie weit es gezogen ist
    let zug = RwSignal::new(None::<(usize, i32, i32)>);
    let ueber = RwSignal::new(None::<usize>);
    let start = StoredValue::new((0, 0));
    let kisten = KISTEN.map(|_| NodeRef::<Div>::new());

    // Etwas daneben zählt auch.
    let kiste_bei = move |e: &PointerEvent| {
        const RAND: f64 = 36.0;
        let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
        kisten.iter().position(|k| {
            k.get_untracked().map(|el| el.get_bounding_client_rect()).is_some_and(|r| {
                (r.left() - RAND..=r.right() + RAND).contains(&x) && (r.top() - RAND..=r.bottom() + RAND).contains(&y)
            })
        })
    };
    let runter = move |e: PointerEvent, i: usize| {
        if e.button() != 0 {
            return;
        }
        if let Some(t) = e.current_target() {
            let _ = t.unchecked_ref::<Element>().set_pointer_capture(e.pointer_id());
        }
        start.set_value((e.client_x(), e.client_y()));
        zug.set(Some((i, 0, 0)));
        geklickt("foto");
    };
    let zieht = move |i: usize| zug.with_untracked(|z| z.is_some_and(|(j, ..)| i == j));
    let bewegt = move |e: PointerEvent, i: usize| {
        if zieht(i) {
            let (x, y) = start.get_value();
            zug.set(Some((i, e.client_x() - x, e.client_y() - y)));
            ueber.set(kiste_bei(&e));
        }
    };
    let ende = move || {
        zug.set(None);
        ueber.set(None);
    };
    let hoch = move |e: PointerEvent, i: usize| {
        if !zieht(i) {
            return;
        }
        let k = kiste_bei(&e);
        ende();
        let (_, name, richtig) = FOTOS[i];
        if k == Some(richtig) {
            einsortiert.update(|l| l.push(i));
            emit(Ereignis::mit_name(EreignisTyp::Abgelegt, name).ziel(KISTEN[richtig].1));
            emit(Ereignis::fortschritt(einsortiert.with_untracked(Vec::len)));
        }
    };

    let foto = move |i: usize| {
        let (bild, name, _) = FOTOS[i];
        let liegt_da = Memo::new(move |_| einsortiert.with(|l| !l.contains(&i)));
        let verschoben = Memo::new(move |_| zug.get().filter(|(j, ..)| i == *j));
        view! {
            <div class="bn-foto-platz">
                {move || {
                    liegt_da
                        .get()
                        .then(|| {
                            view! {
                                <div
                                    class=move || {
                                        if verschoben.get().is_some() { "bn-foto bn-foto-zieht" } else { "bn-foto" }
                                    }
                                    data-tutor="foto"
                                    style=move || {
                                        verschoben
                                            .get()
                                            .map(|(_, x, y)| {
                                                format!("transform:translate({x}px, {y}px) rotate(3deg)")
                                            })
                                            .unwrap_or_default()
                                    }
                                    on:pointerdown=move |e| runter(e, i)
                                    on:pointermove=move |e| bewegt(e, i)
                                    on:pointerup=move |e| hoch(e, i)
                                    on:pointercancel=move |_| ende()
                                >
                                    <span class="bn-foto-bild">{bild}</span>
                                    <span class="bn-foto-name">{name}</span>
                                </div>
                            }
                        })
                }}
            </div>
        }
    };
    let kiste = move |k: usize| {
        let (id, name, bild) = KISTEN[k];
        view! {
            <div
                node_ref=kisten[k]
                class=move || if ueber.get() == Some(k) { "bn-sortkiste bn-sortkiste-an" } else { "bn-sortkiste" }
                data-tutor=format!("kiste:{id}")
            >
                <div class="bn-sortkiste-inhalt">
                    {move || {
                        let drin = einsortiert.get();
                        (0..FOTOS.len())
                            .filter(|i| FOTOS[*i].2 == k && drin.contains(i))
                            .map(|i| view! { <span class="bn-mini">{FOTOS[i].0}</span> })
                            .collect_view()
                    }}
                </div>
                <div class="bn-sortkiste-front">{format!("{bild} {name}")}</div>
            </div>
        }
    };

    view! {
        <div class="bn-stage bn-ziehen">
            <div class="bn-tisch">{(0..FOTOS.len()).map(foto).collect_view()}</div>
            <div class="bn-kisten">{(0..KISTEN.len()).map(kiste).collect_view()}</div>
        </div>
    }
}

// ======================================================================
// Mausrad: lange Bildergeschichte vom Sommerfest.
// gescrollt (gedrosselt); Fortschritt = Anzahl erreichter Bilder (von 8; Bild 8 = Fund).
// ======================================================================

const GESCHICHTE: [(&str, &str, &str); 8] = [
    ("🖱️", "Das Sommerfest. Dreh am Mausrad nach unten.", "#fff1c9"),
    ("🌅", "Früh am Morgen ist alles noch still.", "#ffe0cc"),
    ("⛺", "Zelte und Tische werden aufgebaut.", "#d7efd0"),
    ("🎏", "Girlanden und Lichter hängen jetzt überall.", "#d6e8fa"),
    ("🚶‍♀️🚶‍♂️", "Die ersten Gäste kommen.", "#f3dcf5"),
    ("🍰🍉", "Es gibt Kuchen, Obst und kalte Getränke.", "#ffe3e8"),
    ("🎶🪕", "Die Band spielt. Alle singen mit.", "#e0f0d4"),
    ("🏆🖼️", "Ganz unten gefunden: das goldene Foto vom Sommerfest!", "#ffe9a0"),
];

#[component]
pub fn Mausrad() -> impl IntoView {
    let rolle = NodeRef::<Div>::new();
    // erreichte Bilder und Zeit der letzten Meldung
    let stand = geteilt(RefCell::new((1usize, 0.0)));

    let gescrollt = move |_| {
        let Some(el) = rolle.get_untracked() else { return };
        if jetzt() - stand.borrow().1 > 150.0 {
            stand.borrow_mut().1 = jetzt();
            emit(Ereignis::neu(EreignisTyp::Gescrollt));
        }
        let (oben, hoehe) = (f64::from(el.scroll_top()), f64::from(el.client_height()));
        let kinder = el.children();
        let n = (0..kinder.length())
            .filter_map(|i| kinder.item(i))
            .enumerate()
            .filter(|(i, k)| {
                let k: &HtmlElement = k.unchecked_ref();
                let (k_oben, k_hoehe) = (f64::from(k.offset_top()), f64::from(k.offset_height()));
                // Das gefundene Bild zählt erst, wenn es fast ganz zu sehen ist
                // (sonst „Geschafft!“ bei halb verdecktem Bild).
                if i + 1 == GESCHICHTE.len() {
                    (oben + hoehe).min(k_oben + k_hoehe) - oben.max(k_oben) >= k_hoehe * 0.85
                } else {
                    k_oben < oben + hoehe * 0.75
                }
            })
            .count();
        if n > stand.borrow().0 {
            stand.borrow_mut().0 = n;
            emit(Ereignis::fortschritt(n));
            // Gefunden: ganz ins Bild rollen, damit nichts abgeschnitten bleibt.
            if n == GESCHICHTE.len() {
                let ziel = ScrollToOptions::new();
                ziel.set_top((el.scroll_height() - el.client_height()).into());
                ziel.set_behavior(ScrollBehavior::Smooth);
                el.scroll_to_with_scroll_to_options(&ziel);
            }
        }
    };

    view! {
        <div class="bn-stage bn-rad">
            <div class="bn-rolle" node_ref=rolle data-tutor="geschichte" on:scroll=gescrollt>
                {GESCHICHTE
                    .into_iter()
                    .enumerate()
                    .map(|(i, (bild, text, farbe))| {
                        let fund = i + 1 == GESCHICHTE.len();
                        view! {
                            <section
                                class=if fund { "bn-szene bn-fund" } else { "bn-szene" }
                                style=format!("background:{farbe}")
                                data-tutor=fund.then_some("fund")
                            >
                                <div class="bn-szene-bild">{bild}</div>
                                <p>{text}</p>
                                {(i == 0).then(|| view! { <div class="bn-pfeil">"⬇"</div> })}
                            </section>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
