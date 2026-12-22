use leptos::prelude::*;
use pw_kern::typen::Sprecher;

/// Die Figur im kleinen „Fernseher“.
#[component]
pub fn Fernseher(#[prop(into)] figur: Signal<Sprecher>, breite: u32) -> impl IntoView {
    let name = move || figur.get().name();
    view! {
        <div class="pw-tv-wrap">
            <div class="pw-tv" style=format!("width:{breite}px")>
                <img src=move || format!("bilder/{}.jpg", figur.get().id()) alt=name draggable="false" />
            </div>
            <div class="pw-tv-name">{name}</div>
        </div>
    }
}

/// Ruhiger Stempel „geschafft“.
#[component]
pub fn Stempel(#[prop(optional)] klein: bool, #[prop(default = "geschafft")] text: &'static str) -> impl IntoView {
    view! { <span class=if klein { "pw-stempel pw-klein" } else { "pw-stempel" }>{format!("✓ {text}")}</span> }
}
