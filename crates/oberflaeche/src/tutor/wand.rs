//! Ausstellungswand und Lernpass

use leptos::prelude::*;
use pw_kern::lektionen::LEKTIONEN;
use pw_kern::profil::Profil;
use pw_kern::quests::QUESTS;
use pw_kern::weg::quest_fertig;

use super::figur::Stempel;
use crate::profile::VollbildKnopf;

/// Die Ausstellungswand: 5 Plätze, erhaltene Belohnungen hängen im Bilderrahmen.
#[component]
pub fn Wand(
    profil: Memo<Profil>,
    /// große Ansicht (mit Beschreibung) oder kleine Vorschau
    #[prop(optional)]
    gross: bool,
    /// Dieses Stück wird noch als leerer Platz gezeigt (für die Feier)
    #[prop(optional, into)]
    leer_fuer: Signal<Option<String>>,
) -> impl IntoView {
    let platz = move |q: &'static pw_kern::typen::Quest| {
        let da = Memo::new(move |_| {
            profil.with(|p| quest_fertig(q, &p.erledigt)) && leer_fuer.with(|l| l.as_ref() != Some(&q.id))
        });
        let b = &q.belohnung;
        let rahmen = move || {
            if da.get() {
                view! {
                    <div class="pw-rahmen" title=b.titel.as_str()>
                        <span class="pw-bsym" aria-hidden="true">{b.symbol.as_str()}</span>
                        {(q.id == "q2")
                            .then(|| view! { <span class="pw-schild">{move || profil.with(|p| p.name.clone())}</span> })}
                    </div>
                }
                    .into_any()
            } else {
                view! {
                    <div class="pw-rahmen pw-leer" aria-label=format!("Platz {}: noch frei", q.nummer + 1)>"?"</div>
                }
                    .into_any()
            }
        };
        let plakette = move || {
            if da.get() {
                view! {
                    <strong>{b.titel.as_str()}</strong>
                    <span>{b.beschreibung.as_str()}</span>
                }
                    .into_any()
            } else {
                view! { <span>{format!("Kommt nach Station {}: {}", q.nummer, q.station)}</span> }.into_any()
            }
        };
        view! {
            <div class="pw-slot" data-quest=q.id.as_str()>
                {rahmen}
                {gross.then(|| view! { <div class="pw-plakette">{plakette}</div> })}
            </div>
        }
    };
    view! { <div class=if gross { "pw-wand pw-gross" } else { "pw-wand" }>{QUESTS.iter().map(platz).collect_view()}</div> }
}

/// Lernpass: alle erledigten Aufgaben mit Stempel und „Das kann ich jetzt“.
#[component]
fn Lernpass(profil: Memo<Profil>) -> impl IntoView {
    let p = profil.get_untracked();
    let geschafft: Vec<_> = LEKTIONEN.iter().filter(|l| p.erledigt.contains(&l.id)).collect();
    view! {
        <div class="pw-lernpass">
            <div class="pw-lernpass-kopf">
                <span class="pw-sym">{p.symbol}</span>
                <div>
                    <div class="pw-lernpass-titel">"Dein Lernpass"</div>
                    <div class="pw-soft">{p.name}</div>
                </div>
            </div>
            {if geschafft.is_empty() {
                view! {
                    <p class="pw-soft">
                        "Hier erscheint, was du schon kannst. Jede geschaffte Aufgabe bekommt einen Stempel."
                    </p>
                }
                    .into_any()
            } else {
                view! {
                    <ul class="pw-pass-liste">
                        {geschafft
                            .into_iter()
                            .map(|l| {
                                view! {
                                    <li>
                                        <Stempel klein=true />
                                        <div>
                                            <strong>{l.titel.as_str()}</strong>
                                            <div>{l.kann_jetzt.as_str()}</div>
                                        </div>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            }}
        </div>
    }
}

/// Eigene Ansicht: Wand + Lernpass.
#[component]
pub fn Ausstellungswand(profil: Memo<Profil>, on_zurueck: Callback<()>) -> impl IntoView {
    let fertig = profil.with_untracked(|p| QUESTS.iter().filter(|q| quest_fertig(q, &p.erledigt)).count());
    let stand = if fertig == 0 {
        "Noch ist die Wand leer. Mit jeder Station kommt ein Stück dazu.".into()
    } else {
        format!("{fertig} von {} Plätzen sind schon belegt.", QUESTS.len())
    };
    view! {
        <div class="pw-scroll">
            <div class="pw-page pw-wide">
                <div class="pw-top pw-noprint">
                    <button class="pw-btn pw-sec pw-small" on:click=move |_| on_zurueck.run(())>
                        "← Zurück zur Übersicht"
                    </button>
                    <div style="display:flex;gap:10px;flex-wrap:wrap">
                        <VollbildKnopf klasse="pw-btn pw-sec pw-small" />
                        <button
                            class="pw-btn pw-small"
                            on:click=|_| {
                                let _ = window().print();
                            }
                        >
                            "Lernpass drucken"
                        </button>
                    </div>
                </div>
                <h1 class="pw-h1">"Deine Ausstellungswand"</h1>
                <p class="pw-lead" style="margin-bottom:14px">{stand}</p>
                <Wand profil=profil gross=true />
                <h2 class="pw-h2">"Dein Lernpass"</h2>
                <Lernpass profil=profil />
                <div class="pw-row pw-noprint" style="justify-content:flex-start">
                    <button class="pw-btn" on:click=move |_| on_zurueck.run(())>
                        "Zurück zur Übersicht"
                    </button>
                </div>
            </div>
        </div>
    }
}
