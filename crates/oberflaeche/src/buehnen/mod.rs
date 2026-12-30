//! Übungsflächen (Bühnen) für Quest 0–2: kleine Spiele ohne Windows-Optik.
//! Jede füllt ihren ganzen Platz; Maße in Container-Einheiten (cqmin, cqw, cqh) sind möglich.

mod q0;
mod q1;
mod q2;
mod tastatur;
mod zeige_bild;

pub use tastatur::BILDTASTATUR;

use leptos::prelude::*;
use pw_kern::typen::SpielId;

#[component]
pub fn Spiel(
    spiel: SpielId,
    /// Name aus dem Profil (für das Namens-Spiel)
    name: String,
) -> impl IntoView {
    match spiel {
        SpielId::Zeiger => view! { <q0::Zeiger /> }.into_any(),
        SpielId::Zeigen => view! { <q0::Zeigen /> }.into_any(),
        SpielId::Klicken => view! { <q0::Klicken /> }.into_any(),
        SpielId::Doppelklick => view! { <q1::Doppelklick /> }.into_any(),
        SpielId::Rechtsklick => view! { <q1::Rechtsklick /> }.into_any(),
        SpielId::Ziehen => view! { <q1::Ziehen /> }.into_any(),
        SpielId::Mausrad => view! { <q1::Mausrad /> }.into_any(),
        SpielId::Tasten => view! { <q2::Tasten /> }.into_any(),
        SpielId::Name => view! { <q2::Name name=name /> }.into_any(),
        SpielId::Radiergummi => view! { <q2::Radiergummi /> }.into_any(),
        SpielId::Grossschreiben => view! { <q2::Grossschreiben name=name /> }.into_any(),
    }
}
