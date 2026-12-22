//! Vereinfachtes „Speichern unter“ im Windows-11-Stil: links die bekannte Seitenleiste,
//! rechts die Ordner (Doppelklick öffnet), unten Dateiname und „Speichern“.

use leptos::html::Input;
use leptos::prelude::*;
use pw_kern::store;
use pw_kern::typen::FsNode;

use super::editor::ist_strg_s;
use super::explorer::{Krumen, pfad};
use super::symbole as s;
use super::zeichnen::{SEITENLEISTE, symbol_fuer};
use crate::helfer::{Klicks, fokus_am_anfang, geteilt};
use crate::zustand::waehle;

#[component]
pub fn SpeichernDialog() -> impl IntoView {
    let ort = waehle(|s| s.speichern.as_ref().map(|x| x.ort.clone()).unwrap_or_default());
    let krumen = waehle(|s| s.speichern.as_ref().map(|x| pfad(s, &x.ort)).unwrap_or_default());
    let inhalt = waehle(|s| {
        let kinder = s.speichern.as_ref().map(|x| s.children_of(&x.ort)).unwrap_or_default();
        kinder.into_iter().cloned().collect::<Vec<FsNode>>()
    });
    let name = RwSignal::new(String::new());
    let auswahl = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        ort.track();
        auswahl.set(None);
    });
    let klicks = geteilt(Klicks::default());
    let feld = NodeRef::<Input>::new();
    fokus_am_anfang(feld);
    let ok = Memo::new(move |_| name.with(|n| !n.trim().is_empty()));

    let element = move |n: FsNode| {
        let klicks = klicks.clone();
        let ordner = n.ist_ordner();
        let (id, titel) = (n.id.clone(), n.name.clone());
        let id2 = id.clone();
        let klasse = move || {
            let markiert = auswahl.with(|a| a.as_ref() == Some(&id2));
            format!(
                "w11-item{}{}",
                if markiert { " w11-item--selected" } else { "" },
                if ordner { "" } else { " w11-item--blass" },
            )
        };
        view! {
            <div
                class=klasse
                data-tutor=ordner.then(|| format!("speichern-ordner:{}", n.name))
                title=n.name.clone()
                on:click=move |e| {
                    e.stop_propagation();
                    if !ordner {
                        // Wie in Windows: Ein Klick auf eine Datei übernimmt ihren Namen (zum Überschreiben).
                        name.set(titel.clone());
                        return;
                    }
                    auswahl.set(Some(id.clone()));
                    if klicks.doppelt(&id, &e) {
                        store::speichern_ort(&id);
                    }
                }
            >
                {symbol_fuer(&n).bild_mit(56, Some("w11-item-icon"))}
                <span class="w11-item-name">{n.name.clone()}</span>
            </div>
        }
    };

    view! {
        <div
            class="w11-dialog-overlay"
            on:click=|e| e.stop_propagation()
            on:contextmenu=|e| {
                e.prevent_default();
                e.stop_propagation();
            }
        >
            <div class="w11-speichern" role="dialog" aria-label="Speichern unter" data-tutor="speichern-fenster">
                <div class="w11-speichern-titel">
                    <span>"Speichern unter"</span>
                    <button
                        type="button"
                        class="w11-winbtn w11-winbtn--close"
                        aria-label="Abbrechen"
                        on:click=|_| store::speichern_abbrechen()
                    >
                        {s::CLOSE.bild(16)}
                    </button>
                </div>

                <div class="w11-navbar">
                    <button
                        type="button"
                        class="w11-navbtn"
                        data-tutor="speichern-hoch"
                        title="Eine Ebene nach oben"
                        aria-label="Eine Ebene nach oben"
                        disabled=move || krumen.with(|k| k.len() < 2)
                        on:click=move |_| {
                            let hoch = krumen.with_untracked(|k| k.iter().rev().nth(1).map(|(id, _)| id.clone()));
                            if let Some(id) = hoch {
                                store::speichern_ort(&id);
                            }
                        }
                    >
                        {s::UP.bild(22)}
                    </button>
                    <div class="w11-address" aria-label="Adressleiste" data-tutor="speichern-adresse">
                        <Krumen krumen=krumen on_klick=Callback::new(|id: String| store::speichern_ort(&id)) />
                    </div>
                </div>

                <div class="w11-body">
                    <nav class="w11-sidebar" aria-label="Seitenleiste">
                        {SEITENLEISTE
                            .map(|(id, name, symbol)| {
                                let aktiv = move || krumen.with(|k| k.first().is_some_and(|(x, _)| x == id));
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if aktiv() { "w11-side-item w11-side-item--active" } else { "w11-side-item" }
                                        }
                                        data-tutor=format!("speichern-seitenleiste:{name}")
                                        on:click=move |_| store::speichern_ort(id)
                                    >
                                        {symbol.bild(22)}
                                        <span>{name}</span>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </nav>
                    <div class="w11-content" on:click=move |_| auswahl.set(None)>
                        {move || {
                            inhalt
                                .with(Vec::is_empty)
                                .then(|| view! { <div class="w11-empty">"Dieser Ordner ist leer."</div> })
                        }}
                        <div class="w11-grid">
                            <For each=move || inhalt.get() key=|n| (n.id.clone(), n.name.clone()) children=element />
                        </div>
                    </div>
                </div>

                <div class="w11-speichern-fuss">
                    <label class="w11-speichern-zeile">
                        <span>"Dateiname:"</span>
                        <input
                            node_ref=feld
                            class="w11-speichern-name"
                            data-tutor=move || if ok.get() { "speichern-name" } else { "speichern-name-leer" }
                            prop:value=move || name.get()
                            spellcheck="false"
                            autocomplete="off"
                            on:input=move |e| name.set(event_target_value(&e))
                            on:keydown=move |e| {
                                e.stop_propagation();
                                if ist_strg_s(&e) {
                                    e.prevent_default();
                                } else if e.key() == "Enter" && ok.get_untracked() {
                                    store::speichere_unter(&name.get_untracked());
                                } else if e.key() == "Escape" {
                                    e.prevent_default();
                                    store::speichern_abbrechen();
                                }
                            }
                        />
                    </label>
                    <div class="w11-speichern-zeile w11-speichern-typ">
                        <span>"Dateityp:"</span>
                        <span>"Textdateien (*.txt)"</span>
                    </div>
                    <div class="w11-dialog-buttons">
                        <button
                            type="button"
                            class="w11-btn w11-btn--primaer"
                            data-tutor="speichern-ok"
                            disabled=move || !ok.get()
                            on:click=move |_| store::speichere_unter(&name.get_untracked())
                        >
                            "Speichern"
                        </button>
                        <button
                            type="button"
                            class="w11-btn"
                            data-tutor="speichern-abbrechen"
                            on:click=|_| store::speichern_abbrechen()
                        >
                            "Abbrechen"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
