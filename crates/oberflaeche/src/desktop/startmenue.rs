//! Startmenü wie in Windows 11: zentriert über der Taskleiste.

use leptos::prelude::*;
use pw_kern::store;

use super::symbole as s;
use super::zeichnen::{Symbol, programm_symbol};
use crate::helfer::wecker;

const GRAUE: [(&str, Symbol); 5] = [
    ("Einstellungen", s::GRAU_EINSTELLUNGEN),
    ("Rechner", s::GRAU_RECHNER),
    ("Kalender", s::GRAU_KALENDER),
    ("Wetter", s::GRAU_WETTER),
    ("E-Mail", s::GRAU_MAIL),
];

#[component]
pub fn Startmenue() -> impl IntoView {
    let hinweis = RwSignal::new(None::<String>);
    let timer = wecker();
    let zeige_hinweis = move |t: String| {
        hinweis.set(Some(t));
        timer.stelle(3500, move || hinweis.set(None));
    };
    let bei_aus = zeige_hinweis.clone();

    view! {
        <div
            class="w11-startmenu"
            data-tutor="startmenue"
            role="dialog"
            aria-label="Startmenü"
            on:contextmenu=|e| {
                e.prevent_default();
                e.stop_propagation();
            }
            on:click=|e| e.stop_propagation()
        >
            <div class="w11-start-search" aria-hidden="true">
                {s::SEARCH.bild(18)}
                <span>"Nach Apps, Einstellungen und Dokumenten suchen"</span>
            </div>

            <div class="w11-start-head">"Angeheftet"</div>
            <div class="w11-start-grid">
                {["Explorer", "Editor", "Fotos"]
                    .map(|name| {
                        view! {
                            <button
                                type="button"
                                class="w11-start-tile"
                                data-tutor=format!("startmenue:{name}")
                                on:click=move |_| {
                                    store::close_startmenue();
                                    store::open_program(name);
                                }
                            >
                                {programm_symbol(name).bild(48)}
                                <span>{name}</span>
                            </button>
                        }
                    })
                    .collect_view()}
                {GRAUE
                    .map(|(name, symbol)| {
                        let zeige = zeige_hinweis.clone();
                        view! {
                            <button
                                type="button"
                                class="w11-start-tile w11-start-tile--grey"
                                on:click=move |_| zeige(
                                    format!(
                                        "„{name}“ brauchen wir heute nicht. Zum Üben reichen Explorer, Editor und Fotos.",
                                    ),
                                )
                            >
                                {symbol.bild(48)}
                                <span>{name}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="w11-start-hint" aria-live="polite">
                {move || hinweis.get().unwrap_or_else(|| "\u{a0}".into())}
            </div>

            <div class="w11-start-foot">
                <div class="w11-start-user">
                    <span class="w11-start-avatar" aria-hidden="true">"B"</span>
                    <span>"Benutzer"</span>
                </div>
                <button
                    type="button"
                    class="w11-start-power"
                    title="Ein/Aus"
                    aria-label="Ein/Aus"
                    data-tutor="startmenue:einaus"
                    on:click=move |_| bei_aus("Hier zum Üben nicht nötig. Der Computer bleibt einfach an.".into())
                >
                    {s::POWER.bild(24)}
                </button>
            </div>
        </div>
    }
}
