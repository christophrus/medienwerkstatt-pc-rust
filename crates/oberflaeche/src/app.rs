//! Welche Ansicht ist gerade dran?

use leptos::prelude::*;
use pw_kern::lektionen::lektion;
use pw_kern::profil::Profil;
use pw_kern::quests::quest_fuer;

use crate::helfer::frisch;
use crate::menue::Menue;
use crate::plattform::{setze_vollbild, startparameter};
use crate::profile::{ProfilAssistent, ProfilWahl};
use crate::tutor::{Ausstellungswand, FreiUeben, LektionAnsicht, QuestSzene, Sprachlog, Uebersicht};
use crate::zustand::{beginne_quest, gewaehltes_profil, profil_vorhanden};

#[derive(Clone, PartialEq, Eq, Hash)]
enum Ansicht {
    Start,
    Neu,
    Uebersicht,
    Frei,
    Wand,
    Lektion(String),
    /// Quest-Anfang, danach diese Lektion
    Anfang(String),
}

#[component]
pub fn App() -> impl IntoView {
    let profil_id = RwSignal::new(None::<String>);
    let ansicht = RwSignal::new(Ansicht::Start);
    let profil = gewaehltes_profil(profil_id);

    // Der Startbildschirm füllt immer den ganzen Bildschirm; danach gilt die Einstellung im Profil.
    let zum_start = Callback::new(move |()| {
        setze_vollbild(true);
        profil_id.set(None);
        ansicht.set(Ansicht::Start);
    });
    let oeffne = Callback::new(move |p: Profil| {
        setze_vollbild(p.vollbild);
        profil_id.set(Some(p.id));
        ansicht.set(Ansicht::Uebersicht);
    });
    let zeige = move |a: Ansicht| Callback::new(move |()| ansicht.set(a.clone()));
    let zur_uebersicht = zeige(Ansicht::Uebersicht);
    // Aufgabe starten; ist die Quest noch nicht begonnen, kommt zuerst die Anfangsszene.
    let starte = Callback::new(move |id: String| {
        let neue_quest = quest_fuer(&id)
            .is_some_and(|q| !q.anfang.is_empty() && profil.with_untracked(|p| !p.begonnene_quests.contains(&q.id)));
        ansicht.set(if neue_quest { Ansicht::Anfang(id) } else { Ansicht::Lektion(id) });
    });

    // Ohne Profil gibt es nur Start und „Neu“.
    let gilt = Memo::new(move |_| {
        let da = profil_id.with(|id| id.as_ref().is_some_and(|id| profil_vorhanden(id)));
        match ansicht.get() {
            Ansicht::Neu => Ansicht::Neu,
            a if da => a,
            _ => Ansicht::Start,
        }
    });

    let angemeldet = Memo::new(move |_| !matches!(gilt.get(), Ansicht::Start | Ansicht::Neu));
    let unterwegs = Memo::new(move |_| angemeldet.get() && gilt.get() != Ansicht::Uebersicht);

    let zeichne = move |a: Ansicht| {
        let uebersicht = move || {
            view! {
                <Uebersicht
                    profil=profil
                    on_lektion=starte
                    on_frei=zeige(Ansicht::Frei)
                    on_wand=zeige(Ansicht::Wand)
                    on_wechseln=zum_start
                />
            }
            .into_any()
        };
        match a {
            Ansicht::Start => view! { <ProfilWahl on_wahl=oeffne on_neu=zeige(Ansicht::Neu) /> }.into_any(),
            Ansicht::Neu => view! { <ProfilAssistent on_fertig=oeffne on_abbruch=zum_start /> }.into_any(),
            Ansicht::Uebersicht => uebersicht(),
            Ansicht::Frei => view! { <FreiUeben profil=profil on_uebersicht=zur_uebersicht /> }.into_any(),
            Ansicht::Wand => view! { <Ausstellungswand profil=profil on_zurueck=zur_uebersicht /> }.into_any(),
            // Gibt es die Lektion nicht (mehr), geht es ruhig zurück zur Übersicht.
            Ansicht::Lektion(id) => lektion(&id).map_or_else(uebersicht, |l| {
                view! {
                    <LektionAnsicht profil=profil lektion=l on_uebersicht=zur_uebersicht on_lektion=starte />
                }
                .into_any()
            }),
            Ansicht::Anfang(id) => lektion(&id).zip(quest_fuer(&id)).map_or_else(uebersicht, |(l, q)| {
                let fertig = Callback::new(move |()| {
                    beginne_quest(&profil.with_untracked(|p| p.id.clone()), &q.id);
                    ansicht.set(Ansicht::Lektion(id.clone()));
                });
                view! {
                    <QuestSzene
                        quest=q
                        ende=false
                        profil=profil
                        auto=l.ohne_klick
                        on_fertig=fertig
                        on_pause=zur_uebersicht
                    />
                }
                .into_any()
            }),
        }
    };

    view! {
        <div class="pw-app">
            <Menue
                profil=profil
                angemeldet=angemeldet
                unterwegs=unterwegs
                on_uebersicht=zur_uebersicht
                on_wechseln=zum_start
            />
            {frisch(move || gilt.get(), zeichne)}
            {startparameter().contains("sprachlog").then(|| view! { <Sprachlog /> })}
        </div>
    }
}
