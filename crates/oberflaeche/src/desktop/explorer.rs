//! Explorer-Fenster: Titelleiste, Navigation, Seitenleiste, Symbolansicht.

use std::cell::Cell;

use leptos::html::{Div, Input};
use leptos::portal::Portal;
use leptos::prelude::*;
use pw_kern::store::{self, emit, mit};
use pw_kern::typen::{AblageArt, Ereignis, FsNode, State, root};
use web_sys::MouseEvent;

use super::rahmen::Fensterrahmen;
use super::symbole as s;
use super::zeichnen::{SEITENLEISTE, papierkorb, symbol_fuer};
use super::ziehen::Ziehen;
use super::{MenueArt, papierkorb_voll};
use crate::helfer::{Geteilt, Klicks, geteilt};
use crate::zustand::waehle;

/// Meldet einmal pro Betreten „gezeigt“ (für die Explorer-Tour).
fn gezeigt(name: &'static str) -> impl Fn(MouseEvent) + Copy {
    move |_| emit(Ereignis::gezeigt(name))
}

/// Ordner von oben bis `id`: Kennung und Name
pub fn pfad(s: &State, id: &str) -> Vec<(String, String)> {
    let mut teile = vec![];
    let mut n = s.node(id);
    while let Some(k) = n {
        teile.insert(0, (k.id.clone(), k.name.clone()));
        n = k.parent_id.as_deref().and_then(|p| s.node(p));
    }
    teile
}

#[component]
fn Namensfeld(id: String, name: String, ist_datei: bool) -> impl IntoView {
    let feld = NodeRef::<Input>::new();
    let fertig = geteilt(Cell::new(false));
    // Beim Umbenennen ist nur der Name ohne Endung markiert.
    let bis = name.rfind('.').filter(|p| ist_datei && *p > 0).unwrap_or(name.len());
    let bis = name[..bis].encode_utf16().count() as u32;
    Effect::new(move |_| {
        if let Some(el) = feld.get() {
            let _ = el.focus();
            let _ = el.set_selection_range(0, bis);
        }
    });
    let uebernimm = {
        let fertig = fertig.clone();
        move |wert: String| {
            // Ist das Feld aus einem anderen Grund weg (z. B. neue Aufgabe), gibt es nichts zu übernehmen.
            if !fertig.replace(true) && mit(|s| s.renaming_id.as_ref() == Some(&id)) {
                store::rename(&id, &wert);
            }
        }
    };
    let bei_enter = uebernimm.clone();
    view! {
        <input
            node_ref=feld
            class="w11-rename"
            data-tutor="umbenennen-feld"
            value=name
            spellcheck="false"
            autocomplete="off"
            on:click=|e| e.stop_propagation()
            on:contextmenu=|e| e.stop_propagation()
            on:keydown=move |e| {
                e.stop_propagation();
                match e.key().as_str() {
                    "Enter" => {
                        e.prevent_default();
                        bei_enter(event_target_value(&e));
                    }
                    "Escape" => {
                        e.prevent_default();
                        fertig.set(true);
                        store::cancel_rename();
                    }
                    _ => {}
                }
            }
            on:blur=move |e| uebernimm(event_target_value(&e))
        />
    }
}

#[component]
fn Element(
    id: String,
    ziehen: Ziehen,
    klicks: Geteilt<Klicks>,
    im_papierkorb: Memo<bool>,
    on_menu: Callback<(MouseEvent, MenueArt)>,
) -> impl IntoView {
    let id = StoredValue::new(id);
    let ist = move |x: &String| id.with_value(|id| x == id);
    let knoten = {
        let start = mit(|s| s.node(&id.get_value()).cloned());
        // Das Element verschwindet gleich, wenn es seinen Knoten nicht mehr gibt.
        waehle(move |s| id.with_value(|id| s.node(id).cloned()).or(start.clone()))
    };
    let name = Memo::new(move |_| knoten.with(|n| n.as_ref().map(|n| n.name.clone()).unwrap_or_default()));
    let ordner = Memo::new(move |_| knoten.with(|n| n.as_ref().is_some_and(FsNode::ist_ordner)));
    let markiert = waehle(move |s| s.selected_ids.iter().any(ist));
    let umbenennen = waehle(move |s| s.renaming_id.as_ref().is_some_and(ist));
    let neu = waehle(move |s| s.neu_id.as_ref().is_some_and(ist));
    let ausgeschnitten =
        waehle(move |s| s.clipboard.as_ref().is_some_and(|c| c.mode == AblageArt::Cut && c.ids.iter().any(ist)));

    let klasse = move || {
        let mut k = String::from("w11-item");
        if ziehen.rahmen.with(|r| r.as_ref().map(|r| r.ids.iter().any(ist))).unwrap_or_else(|| markiert.get()) {
            k += " w11-item--selected";
        }
        ziehen.zug.with(|z| {
            if ausgeschnitten.get() || z.as_ref().is_some_and(|z| z.ids.iter().any(ist)) {
                k += " w11-item--cut";
            }
            if z.as_ref().and_then(|z| z.ziel.as_ref()).is_some_and(ist) {
                k += " w11-ablage";
            }
        });
        k
    };
    let klick = move |e: MouseEvent| {
        e.stop_propagation();
        let id = id.get_value();
        if e.button() != 0 || mit(|s| s.renaming_id.as_ref() == Some(&id)) {
            return;
        }
        store::select(Some(&id));
        if klicks.doppelt(&id, &e) && !im_papierkorb.get_untracked() {
            store::open(&id);
        }
    };

    view! {
        <div
            class=klasse
            data-id=id.get_value()
            data-ablage=move || (ordner.get() && !im_papierkorb.get()).then(|| id.get_value())
            data-tutor=move || format!("element:{}", name.get())
            title=move || (!umbenennen.get()).then(|| name.get())
            on:pointerdown=move |e| ziehen.element_runter(&e, id.get_value())
            on:dragstart=|e| e.prevent_default()
            on:click=klick
            on:contextmenu=move |e| {
                e.prevent_default();
                e.stop_propagation();
                let id = id.get_value();
                if !mit(|s| s.selected_ids.contains(&id)) {
                    store::select(Some(&id));
                }
                on_menu.run((e, MenueArt::Element(id)));
            }
        >
            {move || neu.get().then(|| view! { <span class="w11-alias" data-tutor="element:neu" /> })}
            {move || knoten.with(|n| n.as_ref().map(|n| symbol_fuer(n).bild_mit(64, Some("w11-item-icon"))))}
            {move || {
                if umbenennen.get() {
                    let (n, datei) = (name.get_untracked(), !ordner.get_untracked());
                    view! { <Namensfeld id=id.get_value() name=n ist_datei=datei /> }.into_any()
                } else {
                    view! { <span class="w11-item-name">{move || name.get()}</span> }.into_any()
                }
            }}
        </div>
    }
}

#[component]
pub fn Explorer(on_menu: Callback<(MouseEvent, MenueArt)>) -> impl IntoView {
    let ort = waehle(|s| s.explorer.location.clone());
    let im_papierkorb = Memo::new(move |_| ort.with(|o| o == root::TRASH));
    let voll = papierkorb_voll();
    let krumen = waehle(|s| pfad(s, &s.explorer.location));
    let fach = Memo::new(move |_| krumen.with(|k| k.first().map(|(id, _)| id.clone()).unwrap_or_default()));
    let titel = Memo::new(move |_| krumen.with(|k| k.last().map_or("Explorer".into(), |(_, name)| name.clone())));
    let elemente =
        waehle(|s| s.children_of(&s.explorer.location).iter().map(|n| n.id.clone()).collect::<Vec<_>>());
    let ausgewaehlt = waehle(|s| {
        s.selected_ids.iter().filter(|id| s.node(id).is_some_and(|n| n.liegt_in(&s.explorer.location))).count()
    });
    let inhalt = NodeRef::<Div>::new();
    let ziehen = Ziehen::neu(inhalt);
    let klicks = geteilt(Klicks::default());

    // Eigener Verlauf für Zurück/Vor
    let verlauf = RwSignal::new((vec![ort.get_untracked()], 0usize));
    Effect::new(move |_| {
        let ort = ort.get();
        if verlauf.with_untracked(|(l, i)| l[*i] != ort) {
            verlauf.update(|(l, i)| {
                l.truncate(*i + 1);
                l.push(ort);
                *i = l.len() - 1;
            });
        }
    });
    let gehe = move |zurueck: bool| {
        let ziel = verlauf.try_update(|(l, i)| {
            let neu = if zurueck { i.checked_sub(1)? } else { *i + 1 };
            let ziel = l.get(neu)?.clone();
            *i = neu;
            Some(ziel)
        });
        if let Some(ziel) = ziel.flatten() {
            store::navigate(&ziel);
        }
    };

    let ordner_symbol = move || if im_papierkorb.get() { papierkorb(voll.get()) } else { s::FOLDER }.bild(20);
    let seite = move |id: &'static str| {
        move || {
            let aktiv = if fach.with(|f| f == id) { " w11-side-item--active" } else { "" };
            let ziel = ziehen.zug.with(|z| z.as_ref().is_some_and(|z| z.ziel.as_deref() == Some(id)));
            format!("w11-side-item{aktiv}{}", if ziel { " w11-ablage" } else { "" })
        }
    };

    view! {
        <Fensterrahmen name="Explorer" titel=titel klasse="w11-window--explorer" symbol=ordner_symbol>
            <div class="w11-navbar">
                <button
                    type="button"
                    class="w11-navbtn"
                    data-tutor="explorer-zurueck"
                    title="Zurück"
                    aria-label="Zurück"
                    disabled=move || verlauf.with(|(_, i)| *i == 0)
                    on:click=move |_| gehe(true)
                >
                    {s::BACK.bild(22)}
                </button>
                <button
                    type="button"
                    class="w11-navbtn"
                    data-tutor="explorer-vor"
                    title="Vor"
                    aria-label="Vor"
                    disabled=move || verlauf.with(|(l, i)| i + 1 >= l.len())
                    on:click=move |_| gehe(false)
                >
                    {s::FORWARD.bild(22)}
                </button>
                <button
                    type="button"
                    class="w11-navbtn"
                    data-tutor="explorer-hoch"
                    title="Eine Ebene nach oben"
                    aria-label="Eine Ebene nach oben"
                    disabled=move || krumen.with(|k| k.len() < 2)
                    on:click=|_| store::navigate_up()
                >
                    {s::UP.bild(22)}
                </button>
                <div
                    class="w11-address"
                    aria-label="Adressleiste"
                    data-tutor="explorer-adresse"
                    on:mouseenter=gezeigt("explorer-adresse")
                >
                    <span class="w11-address-icon">{ordner_symbol}</span>
                    <Krumen krumen=krumen on_klick=Callback::new(|id: String| store::navigate(&id)) />
                </div>
            </div>

            <div class="w11-body">
                <nav
                    class="w11-sidebar"
                    aria-label="Seitenleiste"
                    data-tutor="explorer-seitenleiste"
                    on:mouseenter=gezeigt("explorer-seitenleiste")
                >
                    {SEITENLEISTE
                        .map(|(id, name, symbol)| {
                            view! {
                                <button
                                    type="button"
                                    class=seite(id)
                                    data-ablage=id
                                    data-tutor=format!("seitenleiste:{name}")
                                    on:click=move |_| store::navigate(id)
                                >
                                    {symbol.bild(22)}
                                    <span>{name}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                    <div class="w11-side-sep" />
                    <button
                        type="button"
                        class=seite(root::TRASH)
                        data-ablage=root::TRASH
                        data-tutor="seitenleiste:Papierkorb"
                        on:click=|_| store::navigate(root::TRASH)
                    >
                        {move || papierkorb(voll.get()).bild(22)}
                        <span>"Papierkorb"</span>
                    </button>
                </nav>

                <div
                    node_ref=inhalt
                    class="w11-content"
                    data-tutor="hintergrund"
                    on:pointerdown=move |e| ziehen.flaeche_runter(&e)
                    on:mouseenter=gezeigt("explorer-inhalt")
                    on:click=|_| store::select(None)
                    on:contextmenu=move |e| {
                        e.prevent_default();
                        e.stop_propagation();
                        on_menu.run((e, MenueArt::Hintergrund));
                    }
                >
                    {move || {
                        elemente
                            .with(Vec::is_empty)
                            .then(|| view! { <div class="w11-empty">"Dieser Ordner ist leer."</div> })
                    }}
                    <div class="w11-grid">
                        <For
                            each=move || elemente.get()
                            key=String::clone
                            children=move |id| {
                                view! {
                                    <Element
                                        id=id
                                        ziehen=ziehen
                                        klicks=klicks.clone()
                                        im_papierkorb=im_papierkorb
                                        on_menu=on_menu
                                    />
                                }
                            }
                        />
                    </div>
                    {move || {
                        ziehen
                            .rahmen
                            .get()
                            .map(|r| {
                                let stil = format!(
                                    "left:{}px;top:{}px;width:{}px;height:{}px",
                                    r.left, r.top, r.width, r.height,
                                );
                                view! { <div class="w11-rahmen" style=stil /> }
                            })
                    }}
                </div>
            </div>

            <div class="w11-statusbar" data-tutor="explorer-status" on:mouseenter=gezeigt("explorer-status")>
                {move || {
                    let wort = |n: usize| if n == 1 { "Element" } else { "Elemente" };
                    let (n, a) = (elemente.with(Vec::len), ausgewaehlt.get());
                    let auswahl = if a > 0 { format!(" · {a} {} ausgewählt", wort(a)) } else { String::new() };
                    format!("{n} {}{auswahl}", wort(n))
                }}
            </div>

            <Portal>{move || ziehen.zug.get().and_then(zieh_bild)}</Portal>
        </Fensterrahmen>
    }
}

/// Was beim Ziehen unter dem Mauszeiger hängt
fn zieh_bild(z: super::ziehen::Zug) -> Option<impl IntoView> {
    let symbol = mit(|s| s.node(z.ids.first()?).map(symbol_fuer))?;
    let ziel = z.ziel.map(|ziel| {
        if ziel == root::TRASH {
            "In den Papierkorb".into()
        } else {
            format!("Nach „{}“ verschieben", mit(|s| s.node(&ziel).map(|n| n.name.clone()).unwrap_or_default()))
        }
    });
    Some(view! {
        <div class="w11-zug" style=format!("left:{}px;top:{}px", z.x, z.y)>
            {symbol.bild(64)}
            {(z.ids.len() > 1).then(|| view! { <span class="w11-zug-zahl">{z.ids.len()}</span> })}
            {ziel.map(|t| view! { <span class="w11-zug-text">{t}</span> })}
        </div>
    })
}

/// Adressleiste: Ordner von oben bis hier, jeder anklickbar
#[component]
pub fn Krumen(krumen: Memo<Vec<(String, String)>>, on_klick: Callback<String>) -> impl IntoView {
    move || {
        let teile = krumen.get();
        let letzter = teile.len().saturating_sub(1);
        teile
            .into_iter()
            .enumerate()
            .map(|(i, (id, name))| {
                view! {
                    {(i > 0).then(|| s::CHEVRON_RIGHT.bild_mit(14, Some("w11-crumb-sep")))}
                    <button
                        type="button"
                        class=if i == letzter { "w11-crumb w11-crumb--last" } else { "w11-crumb" }
                        on:click=move |_| on_klick.run(id.clone())
                    >
                        {name}
                    </button>
                }
            })
            .collect_view()
    }
}
