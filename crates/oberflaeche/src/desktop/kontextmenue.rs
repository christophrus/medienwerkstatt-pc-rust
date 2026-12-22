//! Kontextmenü im Windows-11-Stil. Positioniert sich selbst innerhalb des Desktops.

use leptos::html::Div;
use leptos::prelude::*;
use pw_kern::store::{self, emit, mit};
use pw_kern::typen::{Ereignis, EreignisTyp, Funktion, root};

use super::symbole as s;
use super::zeichnen::Symbol;
use super::{Menue, MenueArt};
use crate::helfer::wecker;

const TASKLEISTE: i32 = 52;
const UNTERMENUE_BREITE: i32 = 240;
const UNTERMENUE_HOEHE: i32 = 96;

type Tun = Callback<()>;

#[component]
fn Punkt(
    #[prop(optional)] tutor: Option<&'static str>,
    #[prop(into)] symbol: ViewFn,
    name: &'static str,
    #[prop(optional)] gesperrt: bool,
    #[prop(optional)] pfeil: bool,
    #[prop(optional_no_strip)] titel: Option<&'static str>,
    #[prop(optional)] beim_zeigen: Option<Tun>,
    #[prop(optional)] beim_klick: Option<Tun>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="menuitem"
            class=if gesperrt { "w11-menu-item w11-menu-item--disabled" } else { "w11-menu-item" }
            data-tutor=tutor
            aria-disabled=gesperrt.then_some("true")
            title=titel
            on:mouseenter=move |_| {
                if let Some(f) = beim_zeigen {
                    f.run(());
                }
            }
            on:click=move |e| {
                e.stop_propagation();
                if let (Some(f), false) = (beim_klick, gesperrt) {
                    f.run(());
                }
            }
        >
            <span class="w11-menu-item-icon">{symbol.run()}</span>
            <span class="w11-menu-item-label">{name}</span>
            {pfeil.then(|| s::CHEVRON_RIGHT.bild_mit(16, Some("w11-menu-item-arrow")))}
        </button>
    }
}

fn klein(x: Symbol) -> impl Fn() -> AnyView + Send + Sync + 'static {
    move || x.bild(22).into_any()
}

/// Platz des Menüs und wohin das Untermenü aufklappt
#[derive(Clone, Copy, PartialEq, Default)]
struct Platz {
    x: i32,
    y: i32,
    links: bool,
    oben: bool,
}

#[component]
pub fn Kontextmenue(
    menue: Menue,
    behaelter: NodeRef<Div>,
    /// `true`: Menü schließt ohne Auswahl → „menue_geschlossen“ melden
    on_zu: Callback<bool>,
    on_endgueltig: Callback<String>,
) -> impl IntoView {
    let selbst = NodeRef::<Div>::new();
    let neu_ref = NodeRef::<Div>::new();
    let platz = RwSignal::new(Platz { x: menue.x, y: menue.y, ..Default::default() });

    // Platz prüfen: am Rand umklappen, nie aus dem Desktop hinaus.
    Effect::new(move |_| {
        let (Some(el), Some(c)) = (selbst.get(), behaelter.get_untracked()) else { return };
        let (cw, ch) = (c.client_width(), c.client_height() - TASKLEISTE);
        let (w, h) = (el.offset_width(), el.offset_height());
        let x = if menue.x + w > cw { menue.x - w } else { menue.x }.min(cw - w - 4).max(4);
        let y = if menue.y + h > ch { menue.y - h } else { menue.y }.min(ch - h - 4).max(4);
        let oben = neu_ref.get_untracked().is_some_and(|n| y + n.offset_top() + UNTERMENUE_HOEHE > ch);
        platz.set(Platz { x, y, links: x + w + UNTERMENUE_BREITE > cw, oben });
    });

    let tue = move |f: Box<dyn Fn() + Send + Sync>| -> Tun {
        Callback::new(move |()| {
            on_zu.run(false);
            f();
        })
    };
    let im_papierkorb = mit(|s| s.explorer.location == root::TRASH);

    let inhalt = match menue.art {
        MenueArt::Element(id) => {
            // Rechtsklick auf eines von mehreren markierten Elementen: Das Menü gilt für alle
            let gemeint = mit(|s| if s.selected_ids.contains(&id) { s.selected_ids.clone() } else { vec![id.clone()] });
            let gemeint = StoredValue::new(gemeint);
            if im_papierkorb {
                let erlaubt = mit(|s| s.freigeschaltet.contains(&Funktion::EndgueltigLoeschen));
                view! {
                    <Punkt
                        tutor="menue:wiederherstellen"
                        symbol=klein(s::RESTORE)
                        name="Wiederherstellen"
                        beim_klick=tue(Box::new(move || store::restore(&gemeint.get_value())))
                    />
                    <Punkt
                        tutor="menue:endgueltig-loeschen"
                        symbol=klein(s::DELETE)
                        name="Endgültig löschen"
                        gesperrt=!erlaubt
                        titel=(!erlaubt).then_some("Das lernst du später.")
                        beim_klick=tue(Box::new(move || on_endgueltig.run(id.clone())))
                    />
                    <div class="w11-menu-sep" />
                    <Punkt symbol=klein(s::INFO) name="Eigenschaften" gesperrt=true />
                }
                    .into_any()
            } else {
                let beschriften = mit(|s| s.settings.beschriftungen);
                let knopf = move |tutor: &'static str, name: &'static str, symbol: Symbol, f: Tun| {
                    view! {
                        <button
                            type="button"
                            role="menuitem"
                            class="w11-menu-icon"
                            data-tutor=tutor
                            title=name
                            aria-label=name
                            on:click=move |e| {
                                e.stop_propagation();
                                f.run(());
                            }
                        >
                            {symbol.bild(24)}
                            {beschriften.then(|| view! { <span class="w11-menu-icon-label">{name}</span> })}
                        </button>
                    }
                };
                // Wert vor `on_zu` holen: Danach ist das Menü samt gespeicherter Auswahl abgebaut.
                let mit_allen = move |f: fn(&[String])| {
                    let ids = gemeint.get_value();
                    tue(Box::new(move || f(&ids)))
                };
                let id2 = id.clone();
                view! {
                    <div class="w11-menu-iconrow">
                        {knopf("menue:ausschneiden", "Ausschneiden", s::CUT, mit_allen(store::cut))}
                        {knopf("menue:kopieren", "Kopieren", s::COPY, mit_allen(store::copy))}
                        {knopf(
                            "menue:umbenennen",
                            "Umbenennen",
                            s::RENAME,
                            tue(Box::new(move || store::start_rename(&id2))),
                        )}
                        {knopf("menue:loeschen", "Löschen", s::DELETE, mit_allen(store::remove))}
                    </div>
                    <div class="w11-menu-sep" />
                    <Punkt
                        tutor="menue:oeffnen"
                        symbol=klein(s::OPEN)
                        name="Öffnen"
                        beim_klick=tue(Box::new(move || store::open(&id)))
                    />
                    <Punkt symbol=klein(s::INFO) name="Eigenschaften" gesperrt=true />
                }
                    .into_any()
            }
        }
        MenueArt::Desktop => view! {
            <Punkt symbol=klein(s::VIEW) name="Ansicht" pfeil=true gesperrt=true />
            <Punkt symbol=klein(s::SORT) name="Sortieren nach" pfeil=true gesperrt=true />
            <Punkt symbol=klein(s::REFRESH) name="Aktualisieren" gesperrt=true />
        }
        .into_any(),
        MenueArt::Hintergrund if im_papierkorb => view! {
            <Punkt symbol=klein(s::VIEW) name="Ansicht" pfeil=true gesperrt=true />
            <Punkt symbol=klein(s::SORT) name="Sortieren nach" pfeil=true gesperrt=true />
        }
        .into_any(),
        MenueArt::Hintergrund => {
            let offen = RwSignal::new(false);
            let timer = wecker();
            let auf = {
                let timer = timer.clone();
                move || {
                    timer.halt();
                    if !offen.get_untracked() {
                        offen.set(true);
                        emit(Ereignis::mit_name(EreignisTyp::UntermenueGeoeffnet, "neu"));
                    }
                }
            };
            let zu_nach = move |ms| timer.stelle(ms, move || offen.set(false));
            let bald_zu = {
                let zu_nach = zu_nach.clone();
                Callback::new(move |()| zu_nach(150))
            };
            let (auf1, auf2, auf3) = (auf.clone(), auf.clone(), StoredValue::new(auf));
            let ort = StoredValue::new(mit(|s| s.explorer.location.clone()));
            let hier = move |f: fn(&str)| {
                let ort = ort.get_value();
                tue(Box::new(move || f(&ort)))
            };
            let (neuer_ordner, neuer_text) = (hier(store::create_folder), hier(store::create_text_file));
            view! {
                <Punkt symbol=klein(s::VIEW) name="Ansicht" pfeil=true gesperrt=true beim_zeigen=bald_zu />
                <Punkt symbol=klein(s::SORT) name="Sortieren nach" pfeil=true gesperrt=true beim_zeigen=bald_zu />
                <div class="w11-menu-sep" />
                <Punkt
                    tutor="menue:einfuegen"
                    symbol=klein(s::PASTE)
                    name="Einfügen"
                    gesperrt=mit(|s| s.clipboard.is_none())
                    beim_zeigen=bald_zu
                    beim_klick=hier(|ort| {
                        store::paste(ort);
                    })
                />
                <div
                    node_ref=neu_ref
                    class="w11-sub-wrap"
                    on:mouseenter=move |_| auf1()
                    on:mouseleave=move |_| zu_nach(450)
                >
                    <button
                        type="button"
                        role="menuitem"
                        aria-haspopup="menu"
                        aria-expanded=move || offen.get().to_string()
                        class=move || if offen.get() { "w11-menu-item w11-menu-item--open" } else { "w11-menu-item" }
                        data-tutor="menue:neu"
                        on:click=move |e| {
                            e.stop_propagation();
                            auf2();
                        }
                    >
                        <span class="w11-menu-item-icon">{s::PLUS.bild(22)}</span>
                        <span class="w11-menu-item-label">"Neu"</span>
                        {s::CHEVRON_RIGHT.bild_mit(16, Some("w11-menu-item-arrow"))}
                    </button>
                    {move || {
                        offen
                            .get()
                            .then(|| {
                                let p = platz.get();
                                let klasse = format!(
                                    "w11-menu w11-submenu{}{}",
                                    if p.links { " w11-submenu--left" } else { "" },
                                    if p.oben { " w11-submenu--up" } else { "" },
                                );
                                view! {
                                    <div class=klasse role="menu" on:mouseenter=move |_| auf3.with_value(|f| f())>
                                        <Punkt
                                            tutor="menue:neu-ordner"
                                            symbol=|| s::FOLDER.bild(24)
                                            name="Ordner"
                                            beim_klick=neuer_ordner
                                        />
                                        <Punkt
                                            tutor="menue:neu-textdokument"
                                            symbol=|| s::TEXT.bild(24)
                                            name="Textdokument"
                                            beim_klick=neuer_text
                                        />
                                    </div>
                                }
                            })
                    }}
                </div>
            }
            .into_any()
        }
    };

    view! {
        <div
            node_ref=selbst
            class="w11-menu w11-menu--main"
            role="menu"
            style=move || {
                let p = platz.get();
                format!("left:{}px;top:{}px", p.x, p.y)
            }
            on:contextmenu=|e| {
                e.prevent_default();
                e.stop_propagation();
            }
        >
            {inhalt}
        </div>
    }
}
