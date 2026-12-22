use leptos::prelude::*;

use super::sprache::protokoll_eintraege;

/// Kleines Protokoll der Sprachausgabe unten links. Nur mit dem Startparameter --sprachlog sichtbar.
#[component]
pub fn Sprachlog() -> impl IntoView {
    let zeilen = move || {
        let liste = protokoll_eintraege();
        let letzte = liste[liste.len().saturating_sub(14)..].to_vec();
        letzte
            .into_iter()
            .map(|e| {
                view! {
                    <div>
                        <span>{format!("{:.1} s", e.ms / 1000.0)}</span>
                        " "
                        {e.was}
                        {(!e.text.is_empty()).then(|| view! { <em>{format!(" – {}", e.text)}</em> })}
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <div class="pw-sprachlog" aria-hidden="true">
            <b>"Sprachausgabe"</b>
            {zeilen}
        </div>
    }
}
