//! Das Menü der PC-Werkstatt: Esc-Taste oder „☰ Menü“. Es liegt über allem und hält so lange die Anleitung an.

use std::sync::LazyLock;

use leptos::html::Dialog;
use leptos::prelude::*;
use pw_kern::profil::Profil;
use web_sys::KeyboardEvent;

use crate::helfer::{geteilt, lausche_hier};
use crate::plattform::{beende, im_programm};
use crate::profile::Einstellungen;

#[derive(Clone, Copy, PartialEq)]
enum Lage {
    Zu,
    Menue,
    Einstellungen,
}

static LAGE: LazyLock<ArcRwSignal<Lage>> = LazyLock::new(|| ArcRwSignal::new(Lage::Zu));

pub fn menue_offen() -> bool {
    LAGE.get_untracked() != Lage::Zu
}

/// Wie [`menue_offen`], aber mit Benachrichtigung: Solange das Menü offen ist, wartet das Gespräch.
pub fn angehalten() -> bool {
    LAGE.get() != Lage::Zu
}

pub fn oeffne_einstellungen() {
    LAGE.set(Lage::Einstellungen);
}

/// Für die Knopfleiste neben den Übungen: ins Menü auch ohne Tastatur
#[component]
pub fn MenueKnopf(klasse: &'static str) -> impl IntoView {
    view! {
        <button
            class=format!("{klasse} pw-noprint")
            title="Geht auch mit der Esc-Taste"
            on:click=|_| LAGE.set(Lage::Menue)
        >
            "☰ Menü"
        </button>
    }
}

/// Einmal in der App, vor den Ansichten: Der Tastenhörer muss vor deren Hörern drankommen.
#[component]
pub fn Menue(
    profil: Memo<Profil>,
    /// Ist ein Profil gewählt?
    angemeldet: Memo<bool>,
    /// Angemeldet und nicht schon auf der Übersicht
    unterwegs: Memo<bool>,
    on_uebersicht: Callback<()>,
    on_wechseln: Callback<()>,
) -> impl IntoView {
    LAGE.set(Lage::Zu);
    lausche_hier(&window(), "keydown", true, |e: KeyboardEvent| {
        let esc = e.key() == "Escape";
        if menue_offen() {
            // Solange das Menü offen ist, erreichen Tasten die Übung nicht.
            e.stop_immediate_propagation();
            if esc {
                e.prevent_default();
                if !e.repeat() {
                    LAGE.set(Lage::Zu);
                }
            }
        } else if esc && !e.repeat() {
            // Esc schließt zuerst Menüs und Eingaben der Übung. Nur wenn es dort nichts zu tun gab, kommt das Menü.
            set_timeout(
                move || {
                    if !e.default_prevented() {
                        LAGE.set(Lage::Menue);
                    }
                },
                std::time::Duration::ZERO,
            );
        }
    });
    lausche_hier(&window(), "keyup", true, |e: KeyboardEvent| {
        if menue_offen() {
            e.stop_immediate_propagation();
        }
    });

    let lage = LAGE.clone();
    let lage = Memo::new(move |_| lage.get());
    let offen = Memo::new(move |_| lage.get() != Lage::Zu);
    let schliesse = Callback::new(|()| LAGE.set(Lage::Zu));
    let danach = move |dann: Callback<()>| {
        move |_| {
            LAGE.set(Lage::Zu);
            dann.run(());
        }
    };
    let punkte = move || {
        view! {
            <div class="pw-modal-bg">
                <div class="pw-modal pw-menue">
                    <h1 class="pw-h1">"Menü"</h1>
                    <button class="pw-btn" on:click=move |_| schliesse.run(())>
                        "Weitermachen"
                    </button>
                    {move || {
                        unterwegs
                            .get()
                            .then(|| {
                                view! {
                                    <button class="pw-btn pw-sec" on:click=danach(on_uebersicht)>
                                        "Zur Übersicht"
                                    </button>
                                }
                            })
                    }}
                    {move || {
                        angemeldet
                            .get()
                            .then(|| {
                                view! {
                                    <button class="pw-btn pw-sec" on:click=|_| oeffne_einstellungen()>
                                        "Einstellungen"
                                    </button>
                                    <button class="pw-btn pw-sec" on:click=danach(on_wechseln)>
                                        "Profil wechseln"
                                    </button>
                                }
                            })
                    }}
                    {im_programm()
                        .then(|| {
                            view! {
                                <button class="pw-btn pw-sec" on:click=|_| beende()>
                                    "PC-Werkstatt beenden"
                                </button>
                            }
                        })}
                </div>
            </div>
        }
    };
    let geloescht = Callback::new(move |()| {
        LAGE.set(Lage::Zu);
        on_wechseln.run(());
    });

    move || {
        offen.get().then(|| {
            // Ein echter Dialog: liegt über allem, und der Rest ist so lange nicht erreichbar.
            let dialog = NodeRef::<Dialog>::new();
            let vorher = geteilt(document().active_element());
            Effect::new(move |_| {
                if let Some(d) = dialog.get() {
                    let _ = d.show_modal();
                }
            });
            on_cleanup(move || {
                // Danach steht der Cursor wieder da, wo er war.
                set_timeout(
                    move || {
                        use wasm_bindgen::JsCast;
                        if let Some(e) = vorher.as_ref().as_ref().and_then(|e| e.dyn_ref::<web_sys::HtmlElement>()) {
                            let _ = e.focus();
                        }
                    },
                    std::time::Duration::ZERO,
                );
            });
            view! {
                <dialog node_ref=dialog class="pw-dialog" aria-label="Menü" on:close=move |_| schliesse.run(())>
                    {move || match lage.get() {
                        Lage::Einstellungen => {
                            view! { <Einstellungen profil=profil on_zu=schliesse on_geloescht=geloescht /> }.into_any()
                        }
                        _ => punkte().into_any(),
                    }}
                </dialog>
            }
        })
    }
}
