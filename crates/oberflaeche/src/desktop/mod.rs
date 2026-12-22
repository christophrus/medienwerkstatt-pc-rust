//! Simulierter Windows-11-Desktop. Füllt seinen Elterncontainer.

mod editor;
mod explorer;
mod foto_szenen;
mod fotos;
mod kontextmenue;
mod rahmen;
mod speichern;
mod startmenue;
mod symbole;
mod taskleiste;
mod zeichnen;
mod ziehen;

use leptos::html::{Button, Div};
use leptos::prelude::*;
use pw_kern::store::{self, Antwort, emit, mit};
use pw_kern::typen::{Ereignis, EreignisTyp, root};
use web_sys::{KeyboardEvent, MouseEvent, PointerEvent};

use crate::helfer::{Klicks, fokus_am_anfang, frisch, geteilt, ist_eingabefeld, lausche_hier, trifft};
use crate::zustand::waehle;
use editor::{Editor, datei_name, ist_strg_s};
use explorer::Explorer;
use fotos::Fotos;
use kontextmenue::Kontextmenue;
use speichern::SpeichernDialog;
use startmenue::Startmenue;
use taskleiste::Taskleiste;
use zeichnen::papierkorb;

/// Worauf wurde rechts geklickt?
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MenueArt {
    Desktop,
    /// freie Stelle im Explorer
    Hintergrund,
    Element(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Menue {
    /// Jedes Öffnen ist ein neues Menü.
    nr: u32,
    /// Position relativ zum Desktop
    x: i32,
    y: i32,
    art: MenueArt,
}

pub fn papierkorb_voll() -> Memo<bool> {
    waehle(|s| s.nodes.values().any(|n| n.liegt_in(root::TRASH)))
}

#[component]
pub fn Desktop() -> impl IntoView {
    let explorer_offen = waehle(|s| s.explorer.open);
    let editor_offen = waehle(|s| s.programm_ist_offen("Editor"));
    let fotos_offen = waehle(|s| s.programm_ist_offen("Fotos"));
    let speichern_offen = waehle(|s| s.speichern.is_some());
    let rueckfrage = waehle(|s| s.rueckfrage.is_some());
    let start_offen = waehle(|s| s.startmenue);
    let voll = papierkorb_voll();
    let menue = RwSignal::new(None::<Menue>);
    let endgueltig = RwSignal::new(None::<String>);
    let gewaehlt = RwSignal::new("");
    let behaelter = NodeRef::<Div>::new();
    let klicks = geteilt(Klicks::default());

    let schliesse_menue = move |melden: bool| {
        if menue.with_untracked(Option::is_some) {
            menue.set(None);
            if melden {
                emit(Ereignis::neu(EreignisTyp::MenueGeschlossen));
            }
        }
    };
    let oeffne_menue = Callback::new(move |(e, art): (MouseEvent, MenueArt)| {
        let (links, oben) = behaelter.get_untracked().map_or((0.0, 0.0), |c| {
            let r = c.get_bounding_client_rect();
            (r.left(), r.top())
        });
        let geoeffnet = Ereignis::neu(EreignisTyp::KontextmenueGeoeffnet);
        let ereignis = match &art {
            MenueArt::Desktop => geoeffnet.ziel("desktop"),
            MenueArt::Hintergrund => geoeffnet.ziel("hintergrund"),
            MenueArt::Element(id) => {
                let name = mit(|s| s.node(id).map(|n| n.name.clone())).unwrap_or_default();
                geoeffnet.ziel("element").name(name)
            }
        };
        menue.update(|m| {
            let nr = m.as_ref().map_or(0, |m| m.nr + 1);
            let (x, y) = (f64::from(e.client_x()) - links, f64::from(e.client_y()) - oben);
            *m = Some(Menue { nr, x: x.round() as i32, y: y.round() as i32, art });
        });
        emit(ereignis);
    });

    // Klick außerhalb schließt Kontextmenü und Startmenü. Der Klick geht trotzdem durch, damit z. B. ein
    // Rechtsklick an anderer Stelle direkt ein neues Menü öffnen kann.
    lausche_hier(&document(), "pointerdown", true, move |e: PointerEvent| {
        if !trifft(&e, ".w11-menu") {
            schliesse_menue(true);
        }
        if mit(|s| s.startmenue) && !trifft(&e, ".w11-startmenu, [data-tutor=\"startknopf\"]") {
            store::close_startmenue();
        }
    });

    // Tastatur: Escape, F2, Entf, Strg+C/X/V/S
    lausche_hier(&window(), "keydown", false, move |e: KeyboardEvent| {
        // Strg+S gilt dem Editor, auch wenn der Cursor gerade nicht im Text steht.
        if ist_strg_s(&e) {
            e.prevent_default();
            if mit(|s| s.aktives_fenster() == Some("Editor")) {
                store::speichere_editor(None);
            }
            return;
        }
        if e.key() == "Escape" {
            if mit(|s| s.rueckfrage.is_some()) {
                store::beantworte_rueckfrage(Antwort::Abbrechen);
            } else if mit(|s| s.startmenue) {
                store::close_startmenue();
            } else if menue.with_untracked(Option::is_some) {
                schliesse_menue(true);
            } else if endgueltig.with_untracked(Option::is_some) {
                endgueltig.set(None);
            } else {
                return;
            }
            e.prevent_default();
            return;
        }
        if ist_eingabefeld(&e) || endgueltig.with_untracked(Option::is_some) {
            return;
        }
        let ort_und_wahl = mit(|s| {
            let bereit = s.explorer.open
                && !s.ist_minimiert("Explorer")
                && s.renaming_id.is_none()
                && s.rueckfrage.is_none()
                && s.explorer.location != root::TRASH;
            let ort = s.explorer.location.clone();
            let hier = |id: &&String| s.node(id).is_some_and(|n| n.liegt_in(&ort));
            let wahl: Vec<String> = s.selected_ids.iter().filter(hier).cloned().collect();
            bereit.then_some((ort, wahl, s.clipboard.is_some()))
        });
        let Some((ort, wahl, ablage)) = ort_und_wahl else { return };
        let strg = e.ctrl_key() || e.meta_key();
        match e.key().to_lowercase().as_str() {
            "f2" if wahl.len() == 1 => store::start_rename(&wahl[0]),
            "delete" if !wahl.is_empty() => store::remove(&wahl),
            "c" if strg && !wahl.is_empty() => store::copy(&wahl),
            "x" if strg && !wahl.is_empty() => store::cut(&wahl),
            "v" if strg && ablage => {
                store::paste(&ort);
            }
            _ => return,
        }
        e.prevent_default();
    });

    // Explorer geschlossen → offenes Menü weg
    Effect::new(move |_| {
        if !explorer_offen.get()
            && menue.with_untracked(|m| m.as_ref().is_some_and(|m| m.art != MenueArt::Desktop))
        {
            menue.set(None);
        }
    });

    let desk_symbol = move |name: &'static str, symbol: ViewFn, oeffne: fn()| {
        let klicks = klicks.clone();
        let korb = name == "Papierkorb";
        view! {
            <div
                class=move || {
                    if gewaehlt.get() == name { "w11-desk-icon w11-desk-icon--selected" } else { "w11-desk-icon" }
                }
                data-tutor=format!("desktop:{name}")
                data-ablage=korb.then_some(root::TRASH)
                on:mouseenter=move |_| {
                    emit(Ereignis::gezeigt("desktop-symbol"));
                    if korb {
                        emit(Ereignis::gezeigt("papierkorb"));
                    }
                }
                on:click=move |e| {
                    e.stop_propagation();
                    gewaehlt.set(name);
                    if klicks.doppelt(name, &e) {
                        oeffne();
                    }
                }
                on:contextmenu=move |e| {
                    e.prevent_default();
                    e.stop_propagation();
                    gewaehlt.set(name);
                }
            >
                {symbol.run()}
                <span class="w11-desk-label">{name}</span>
            </div>
        }
    };

    view! {
        <div
            node_ref=behaelter
            class="w11-desktop"
            on:click=move |_| gewaehlt.set("")
            on:contextmenu=move |e| {
                e.prevent_default();
                gewaehlt.set("");
                oeffne_menue.run((e, MenueArt::Desktop));
            }
        >
            <div
                class="w11-desk-bg"
                data-tutor="hintergrundbild"
                on:mouseenter=|_| emit(Ereignis::gezeigt("hintergrundbild"))
            />
            <div class="w11-desk-icons">
                {desk_symbol("Explorer", (|| symbole::EXPLORER.bild(56)).into(), || store::open_explorer(None))}
                {desk_symbol(
                    "Papierkorb",
                    (move || move || papierkorb(voll.get()).bild(56)).into(),
                    || store::open_explorer(Some(root::TRASH)),
                )}
            </div>

            {move || explorer_offen.get().then(|| view! { <Explorer on_menu=oeffne_menue /> })}
            {move || editor_offen.get().then(|| view! { <Editor /> })}
            {move || fotos_offen.get().then(|| view! { <Fotos /> })}

            <Taskleiste />
            {move || start_offen.get().then(|| view! { <Startmenue /> })}

            {frisch(
                move || menue.get(),
                move |m| {
                    m.map(|m| {
                        view! {
                            <Kontextmenue
                                menue=m
                                behaelter=behaelter
                                on_zu=Callback::new(schliesse_menue)
                                on_endgueltig=Callback::new(move |id| endgueltig.set(Some(id)))
                            />
                        }
                    })
                },
            )}

            {move || speichern_offen.get().then(|| view! { <SpeichernDialog /> })}
            {move || rueckfrage.get().then(|| view! { <Rueckfrage /> })}
            {move || {
                endgueltig
                    .get()
                    .and_then(|id| {
                        let name = mit(|s| s.node(&id).map(|n| n.name.clone()))?;
                        let zu = Callback::new(move |()| endgueltig.set(None));
                        Some(view! { <EndgueltigLoeschen id=id name=name on_zu=zu /> })
                    })
            }}
        </div>
    }
}

/// Dunkler Hintergrund mit einem Fenster in der Mitte
#[component]
fn Dialog(name: &'static str, titel: &'static str, children: Children) -> impl IntoView {
    view! {
        <div
            class="w11-dialog-overlay"
            on:click=|e| e.stop_propagation()
            on:contextmenu=|e| {
                e.prevent_default();
                e.stop_propagation();
            }
        >
            <div class="w11-dialog" role="alertdialog" aria-label=name>
                <div class="w11-dialog-title">{titel}</div>
                {children()}
            </div>
        </div>
    }
}

#[component]
fn Rueckfrage() -> impl IntoView {
    let text = waehle(|s| match datei_name(s) {
        Some(n) => format!("In „{n}“ hast du etwas geändert."),
        None => "Der Text hat noch keinen Namen und keinen Platz.".into(),
    });
    let erster = NodeRef::<Button>::new();
    fokus_am_anfang(erster);
    view! {
        <Dialog name="Änderungen speichern?" titel="Möchtest du die Änderungen speichern?">
            <div class="w11-dialog-text">{move || text.get()}</div>
            <div class="w11-dialog-buttons">
                <button
                    node_ref=erster
                    type="button"
                    class="w11-btn w11-btn--primaer"
                    data-tutor="rueckfrage:speichern"
                    on:click=|_| store::beantworte_rueckfrage(Antwort::Speichern)
                >
                    "Speichern"
                </button>
                <button
                    type="button"
                    class="w11-btn"
                    data-tutor="rueckfrage:nicht-speichern"
                    on:click=|_| store::beantworte_rueckfrage(Antwort::NichtSpeichern)
                >
                    "Nicht speichern"
                </button>
                <button
                    type="button"
                    class="w11-btn"
                    data-tutor="rueckfrage:abbrechen"
                    on:click=|_| store::beantworte_rueckfrage(Antwort::Abbrechen)
                >
                    "Abbrechen"
                </button>
            </div>
        </Dialog>
    }
}

#[component]
fn EndgueltigLoeschen(id: String, name: String, on_zu: Callback<()>) -> impl IntoView {
    let nein = NodeRef::<Button>::new();
    fokus_am_anfang(nein);
    view! {
        <Dialog name="Endgültig löschen" titel="Wirklich endgültig löschen?">
            <div class="w11-dialog-text">
                {format!("„{name}“ wird dauerhaft gelöscht. Das kann man nicht rückgängig machen.")}
            </div>
            <div class="w11-dialog-buttons">
                <button
                    type="button"
                    class="w11-btn w11-btn--danger"
                    data-tutor="dialog:ja"
                    on:click=move |_| {
                        store::purge(&id);
                        on_zu.run(());
                    }
                >
                    "Ja, endgültig löschen"
                </button>
                <button
                    node_ref=nein
                    type="button"
                    class="w11-btn"
                    data-tutor="dialog:abbrechen"
                    on:click=move |_| on_zu.run(())
                >
                    "Abbrechen"
                </button>
            </div>
        </Dialog>
    }
}
