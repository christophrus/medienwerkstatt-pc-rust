//! Quest-Anfang (Ilona und Klaus nebeneinander im Fernseher, Texte nacheinander)
//! oder Quest-Ende (Texte, danach Feier mit Wanderung des Belohnungsstücks an die Wand).

use std::cell::RefCell;

use leptos::html::Div;
use leptos::prelude::*;
use pw_kern::profil::Profil;
use pw_kern::quests::{feier_text, fuelle};
use pw_kern::typen::{Quest, Sprecher};

use super::figur::Fernseher;
use super::sprache::{self, Warten, sprich, sprich_und_warte};
use super::wand::Wand;
use crate::helfer::{geteilt, wecker};
use crate::profile::VollbildKnopf;

#[component]
pub fn QuestSzene(
    quest: &'static Quest,
    /// Anfang oder Ende der Station?
    ende: bool,
    profil: Memo<Profil>,
    /// Für Menschen, die nicht klicken können: Texte laufen von allein weiter, Vorlesen immer an.
    auto: bool,
    on_fertig: Callback<()>,
    on_pause: Callback<()>,
) -> impl IntoView {
    let texte = if ende { &quest.ende } else { &quest.anfang };
    profil.with_untracked(|p| sprache::setze_name(&p.name));
    let nr = RwSignal::new(0usize);
    let feier = Memo::new(move |_| ende && nr.get() >= texte.len());
    let sprecher = Memo::new(move |_| {
        texte.get(nr.get().min(texte.len().saturating_sub(1))).map_or(Sprecher::Ilona, |s| s.sprecher)
    });
    let text = Memo::new(move |_| {
        if feier.get() {
            return feier_text(quest);
        }
        texte.get(nr.get()).map(|s| profil.with(|p| fuelle(&s.text, &p.name))).unwrap_or_default()
    });
    let weiter = move || {
        let i = nr.try_get_untracked().unwrap_or(0);
        if i + 1 < texte.len() || (ende && i + 1 == texte.len()) {
            nr.set(i + 1);
        } else {
            on_fertig.run(());
        }
    };

    // Vorlesen; im Auto-Modus zusätzlich automatisch weiter
    let warten = geteilt(RefCell::new(None::<Warten>));
    let vorlesen = Memo::new(move |_| profil.with(|p| p.sprache));
    let warten2 = warten.clone();
    Effect::new(move |_| {
        nr.track();
        let (text, figur, laut) = (text.get_untracked(), sprecher.get_untracked(), vorlesen.get());
        drop(warten2.replace(None));
        if text.is_empty() {
        } else if auto {
            // Feier: etwas länger stehen lassen, damit man die Wanderung sieht
            let pause = if feier.get_untracked() { 3500 } else { 1500 };
            warten2.replace(Some(sprich_und_warte(&text, figur, pause, weiter)));
        } else if laut {
            sprich(&[&text], figur);
        } else {
            sprache::stoppe();
        }
    });
    on_cleanup(move || {
        drop(warten.replace(None));
        sprache::stoppe();
    });

    let figur = move |f: Sprecher| {
        view! {
            <div class=move || {
                if sprecher.get() == f { "pw-szene-fig pw-spricht" } else { "pw-szene-fig" }
            }>
                <Fernseher figur=f breite=230 />
            </div>
        }
    };
    let gespraech = move || {
        view! {
            <div class="pw-szene-tvs">{figur(Sprecher::Ilona)} {figur(Sprecher::Klaus)}</div>
            <div class="pw-bubble pw-szene-text" aria-live="polite">
                <span class="pw-szene-wer">{move || sprecher.get().name()}</span>
                {move || text.get()}
            </div>
        }
    };
    let beschriftung = move || if !ende && nr.get() + 1 >= texte.len() { "Los geht’s" } else { "Weiter" };

    view! {
        <div class="pw-szene" role="region" aria-label=if ende { "Ende der Station" } else { "Anfang der Station" }>
            <VollbildKnopf klasse="pw-btn pw-sec pw-small pw-ecke" />
            <div class="pw-szene-kopf">{format!("Station {}: {}", quest.nummer, quest.titel)}</div>
            {move || {
                if feier.get() {
                    view! { <Feier quest=quest profil=profil text=feier_text(quest) /> }.into_any()
                } else {
                    gespraech().into_any()
                }
            }}
            <div class="pw-szene-knoepfe">
                {if auto {
                    view! { <div class="pw-gleich">"Gleich geht es weiter …"</div> }.into_any()
                } else {
                    view! {
                        <button class="pw-btn pw-weiter pw-ruft" on:click=move |_| weiter()>
                            {beschriftung}
                            " "
                            <span aria-hidden="true">"▶"</span>
                        </button>
                    }
                        .into_any()
                }}
                <button class="pw-btn pw-sec" on:click=move |_| on_pause.run(())>
                    "Pause"
                </button>
            </div>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Flug {
    Gross,
    Fliegt { x: f64, y: f64, s: f64 },
    Da,
}

/// Das Belohnungsstück erscheint groß und wandert dann sanft an seinen Platz an der Ausstellungswand.
#[component]
fn Feier(quest: &'static Quest, profil: Memo<Profil>, text: String) -> impl IntoView {
    let flug = RwSignal::new(Flug::Gross);
    let buehne = NodeRef::<Div>::new();
    let stueck = NodeRef::<Div>::new();
    let timer = wecker();

    // Wie weit ist es vom großen Stück bis zu seinem Platz?
    let weg = move || {
        let platz = format!("[data-quest=\"{}\"] .pw-rahmen", quest.id);
        let ziel = buehne.get_untracked()?.query_selector(&platz).ok().flatten()?.get_bounding_client_rect();
        let von = stueck.get_untracked()?.get_bounding_client_rect();
        Some(Flug::Fliegt {
            x: ziel.left() + ziel.width() / 2.0 - (von.left() + von.width() / 2.0),
            y: ziel.top() + ziel.height() / 2.0 - (von.top() + von.height() / 2.0),
            s: ziel.width() / von.width(),
        })
    };
    let ruhig = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    if ruhig {
        flug.set(Flug::Da);
    } else {
        let timer2 = timer.clone();
        timer.stelle(2200, move || {
            flug.set(weg().unwrap_or(Flug::Da));
            timer2.stelle(2300, move || flug.set(Flug::Da));
        });
    }

    let da = Memo::new(move |_| flug.get() == Flug::Da);
    let b = &quest.belohnung;
    view! {
        <div class="pw-feier">
            <div class="pw-bubble pw-szene-text" aria-live="polite">{text}</div>
            <div class="pw-feier-buehne" node_ref=buehne>
                <div
                    node_ref=stueck
                    class=move || if da.get() { "pw-stueck pw-weg" } else { "pw-stueck" }
                    style=move || match flug.get() {
                        Flug::Fliegt { x, y, s } => format!("transform:translate({x}px, {y}px) scale({s})"),
                        _ => String::new(),
                    }
                >
                    <span class="pw-bsym">{b.symbol.as_str()}</span>
                </div>
                <div class="pw-feier-wand">
                    <Wand profil=profil leer_fuer=Signal::derive(move || (!da.get()).then(|| quest.id.clone())) />
                </div>
            </div>
            <div class="pw-feier-titel">
                {move || if da.get() { "Es hängt jetzt an deiner Ausstellungswand." } else { b.titel.as_str() }}
            </div>
        </div>
    }
}
