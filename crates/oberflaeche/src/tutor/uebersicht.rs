//! Übersicht: Begrüßung und der Weg durch die Werkstatt

use leptos::prelude::*;
use pw_kern::lektionen::lektion;
use pw_kern::profil::Profil;
use pw_kern::quests::{QUESTS, fuelle};
use pw_kern::typen::{Quest, Sprecher};
use pw_kern::weg::{alle_erledigt, naechste_vorhandene, quest_fertig, quest_vorhanden};

use super::figur::{Fernseher, Stempel};
use super::wand::Wand;
use crate::profile::{Einstellungen, Fusszeile, VollbildKnopf};

/// Noch nie eine Aufgabe geöffnet: Dann gibt es nichts „weiterzumachen“.
fn ist_neu(p: &Profil) -> bool {
    p.erledigt.is_empty() && p.letzte_lektion.is_none()
}

/// Empfohlene Aufgabe; keine, wenn alles geschafft ist
fn empfohlen(p: &Profil) -> Option<&'static str> {
    naechste_vorhandene(&p.erledigt).filter(|_| !alle_erledigt(&p.erledigt))
}

fn begruessung(p: &Profil) -> String {
    let name = &p.name;
    if ist_neu(p) {
        return format!("Hallo {name}! Schön, dass du da bist. Lass uns anfangen!");
    }
    if alle_erledigt(&p.erledigt) {
        return format!(
            "Herzlichen Glückwunsch, {name}! Du hast alle Aufgaben geschafft und die Ausstellung ist eröffnet. Du kannst alles so oft wiederholen, wie du möchtest."
        );
    }
    let rueck = match p.letzte_lektion.as_deref().and_then(lektion) {
        Some(l) if p.erledigt.contains(&l.id) => format!("Letztes Mal hast du „{}“ geschafft.", l.titel),
        Some(l) => format!("Letztes Mal hast du mit „{}“ angefangen.", l.titel),
        None => "Schön, dass du wieder da bist.".into(),
    };
    match empfohlen(p).and_then(lektion) {
        Some(n) => format!("Hallo {name}! {rueck} Als Nächstes: „{}“.", n.titel),
        None => format!(
            "{rueck} Für den Moment hast du alles geschafft, was es gibt. Bald kommt Neues dazu. Du kannst alles noch mal üben."
        ),
    }
}

#[component]
pub fn Uebersicht(
    profil: Memo<Profil>,
    on_lektion: Callback<String>,
    on_frei: Callback<()>,
    on_wand: Callback<()>,
    on_wechseln: Callback<()>,
) -> impl IntoView {
    let einstellungen = RwSignal::new(false);
    // Lernstand beim Öffnen: Hier ändert er sich nur durch einen Import in den Einstellungen.
    let stand = Memo::new(move |_| {
        let mut p = profil.get();
        p.sprache = true;
        p.vollbild = true;
        p.doppelklick_ms = 0;
        p
    });

    let inhalt = move || {
        let p = stand.get();
        let naechste = empfohlen(&p);
        let alles = alle_erledigt(&p.erledigt);
        let neu = ist_neu(&p);
        let hier = if neu { "Hier geht’s los" } else { "Hier geht’s weiter" };
        view! {
            <div class="pw-greet">
                <Fernseher figur=Sprecher::Ilona breite=130 />
                <div class="pw-bubble pw-greet-text">
                    {begruessung(&p)}
                    <div class="pw-greet-aktion">
                        {match naechste {
                            Some(id) => {
                                view! {
                                    <button
                                        class="pw-btn pw-gross-btn"
                                        on:click=move |_| on_lektion.run(id.into())
                                    >
                                        {if neu { "Los geht’s" } else { "Weitermachen" }}
                                    </button>
                                }
                                    .into_any()
                            }
                            None if alles => {
                                view! {
                                    <button class="pw-btn pw-gross-btn" on:click=move |_| on_wand.run(())>
                                        "Zur Ausstellungswand"
                                    </button>
                                }
                                    .into_any()
                            }
                            None => {
                                view! {
                                    <button class="pw-btn pw-gross-btn pw-sec" on:click=move |_| on_frei.run(())>
                                        "Frei üben"
                                    </button>
                                }
                                    .into_any()
                            }
                        }} <span class="pw-soft">"– Ilona"</span>
                    </div>
                </div>
            </div>

            <h2 class="pw-h2">"Dein Weg durch die Werkstatt"</h2>
            <p class="pw-soft pw-weg-hinweis">"Du kannst überall anfangen. Der Weg ist nur ein Vorschlag."</p>

            <div class="pw-weg">
                {QUESTS
                    .iter()
                    .enumerate()
                    .map(|(i, q)| station(i, q, &p, naechste, hier, on_lektion))
                    .collect_view()}
                <button
                    class="pw-halt pw-pos5 pw-wand-karte"
                    aria-label="Zur Ausstellungswand"
                    on:click=move |_| on_wand.run(())
                >
                    <div class="pw-halt-kopf">
                        <span class="pw-halt-nr pw-ziel" aria-hidden="true">"★"</span>
                        <div>
                            <h3>"Die Ausstellung"</h3>
                            <div class="pw-halt-station">"Ausstellungswand ansehen"</div>
                        </div>
                    </div>
                    <Wand profil=profil />
                </button>
            </div>
        }
    };

    view! {
        <div class="pw-scroll">
            <div class="pw-page pw-wide">
                <div class="pw-top">
                    <div class="pw-who">
                        <span class="pw-sym">{move || profil.with(|p| p.symbol.clone())}</span>
                        <strong>{move || profil.with(|p| p.name.clone())}</strong>
                    </div>
                    <div class="pw-seg" style="display:flex;gap:10px;flex-wrap:wrap">
                        <button class="pw-btn pw-sec pw-small" on:click=move |_| on_wand.run(())>
                            "🖼️ Meine Ausstellungswand"
                        </button>
                        <button class="pw-btn pw-sec pw-small" on:click=move |_| einstellungen.set(true)>
                            "⚙ Einstellungen"
                        </button>
                        <VollbildKnopf klasse="pw-btn pw-sec pw-small" auch_an=true />
                        <button class="pw-btn pw-sec pw-small" on:click=move |_| on_wechseln.run(())>
                            "Profil wechseln"
                        </button>
                    </div>
                </div>

                {inhalt}

                <div class="pw-row" style="justify-content:flex-start">
                    <button class="pw-btn pw-sec" on:click=move |_| on_frei.run(())>
                        "Frei üben"
                    </button>
                    <button class="pw-btn pw-sec" on:click=move |_| on_wand.run(())>
                        "Dein Lernpass"
                    </button>
                </div>

                <Fusszeile />
            </div>
            {move || {
                einstellungen
                    .get()
                    .then(|| {
                        let zu = Callback::new(move |()| einstellungen.set(false));
                        view! { <Einstellungen profil=profil on_zu=zu on_geloescht=on_wechseln /> }
                    })
            }}
        </div>
    }
}

/// Eine Station auf dem Weg mit ihren Aufgaben
fn station(
    i: usize,
    q: &'static Quest,
    p: &Profil,
    naechste: Option<&'static str>,
    hier_text: &'static str,
    on_lektion: Callback<String>,
) -> impl IntoView + use<> {
    let fertig = quest_fertig(q, &p.erledigt);
    let hier = naechste.is_some_and(|n| q.lektionen.iter().any(|l| l == n));
    let klasse = format!(
        "pw-halt pw-pos{i}{}{}",
        if fertig { " pw-fertig" } else { "" },
        if hier { " pw-hier" } else { "" },
    );
    let stein = |id: &'static String| {
        let Some(l) = lektion(id) else {
            return view! {
                <li class="pw-stein-zeile pw-stein-bald">
                    <span class="pw-stein" />
                    <span>"kommt bald"</span>
                </li>
            }
            .into_any();
        };
        let ok = p.erledigt.contains(id);
        let empf = naechste == Some(id.as_str());
        let offen = RwSignal::new(false);
        let info = fuelle(&l.beschreibung, &p.name);
        let klasse =
            format!("pw-stein-zeile{}{}", if ok { " pw-ok" } else { "" }, if empf { " pw-empf" } else { "" });
        let vorlesetext = format!(
            "{}{}{}",
            l.titel,
            if ok { ", geschafft" } else { "" },
            if empf { format!(", {hier_text}") } else { String::new() },
        );
        view! {
            <li>
                <button
                    class=klasse
                    aria-label=vorlesetext
                    on:click=move |_| on_lektion.run(id.clone())
                    on:mouseenter=move |_| offen.set(true)
                    on:mouseleave=move |_| offen.set(false)
                    on:focus=move |_| offen.set(true)
                    on:blur=move |_| offen.set(false)
                >
                    <span class="pw-stein" aria-hidden="true">{ok.then_some("✓")}</span>
                    <span class="pw-stein-titel">
                        {l.titel.as_str()}
                        {empf.then(|| view! { <span class="pw-hier-label">{hier_text}</span> })}
                    </span>
                </button>
                {move || offen.get().then(|| view! { <div class="pw-stein-info">{info.clone()}</div> })}
            </li>
        }
        .into_any()
    };
    let steine = if quest_vorhanden(q) {
        view! { <ul class="pw-steine">{q.lektionen.iter().map(stein).collect_view()}</ul> }.into_any()
    } else {
        view! { <div class="pw-bald">"Kommt bald"</div> }.into_any()
    };
    view! {
        <section class=klasse>
            <div class="pw-halt-kopf">
                <span class="pw-halt-nr" aria-hidden="true">{q.nummer}</span>
                <div>
                    <h3>{q.titel.as_str()}</h3>
                    <div class="pw-halt-station">{format!("Station: {}", q.station)}</div>
                </div>
            </div>
            {fertig
                .then(|| {
                    view! {
                        <div class="pw-halt-stempel">
                            <Stempel text="Station geschafft" />
                            " "
                            <span title=q.belohnung.titel.as_str()>{q.belohnung.symbol.as_str()}</span>
                        </div>
                    }
                })}
            {steine}
        </section>
    }
}
