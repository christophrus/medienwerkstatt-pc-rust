use leptos::prelude::*;

use crate::plattform::{setze_vollbild, vollbild, vollbild_moeglich};

/// Sichtbarer Ausgang aus dem Vollbild. Mit `auch_an` lässt es sich dort auch wieder einschalten.
#[component]
pub fn VollbildKnopf(klasse: &'static str, #[prop(optional)] auch_an: bool) -> impl IntoView {
    move || {
        let an = vollbild();
        (an || (auch_an && vollbild_moeglich())).then(|| {
            view! {
                <button class=format!("{klasse} pw-noprint") on:click=move |_| setze_vollbild(!an)>
                    {if an { "Vollbild verlassen" } else { "Vollbild" }}
                </button>
            }
        })
    }
}
