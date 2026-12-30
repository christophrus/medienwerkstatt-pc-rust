//! Hinweis auf der gesperrten Übungsfläche, mit einem Balken, der sich beim Vorlesen (oder Lesen) füllt.

use leptos::prelude::*;

use super::sprache::sprech_stand;
use crate::helfer::alle_ms;

#[component]
pub fn WarteText(children: Children) -> impl IntoView {
    let breite = RwSignal::new(0.0_f64);
    // Nicht sofort: Beim Einblenden gilt noch der Stand des vorigen Textes.
    alle_ms(150, move || {
        let (jetzt, max) = (sprech_stand().min(1.0), breite.get_untracked());
        // Nie rückwärts, außer es beginnt von vorn („Noch mal vorlesen“)
        let neu = if jetzt < 0.1 && max > 0.2 { jetzt } else { max.max(jetzt) };
        if neu != max {
            breite.set(neu);
        }
    });
    view! {
        <div class="pw-lock-text pw-warten">
            {children()} <div class="pw-balken" aria-hidden="true">
                <div style=move || format!("width:{}%", breite.get() * 100.0) />
            </div>
        </div>
    }
}
