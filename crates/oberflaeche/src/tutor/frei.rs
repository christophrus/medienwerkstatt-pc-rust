use leptos::prelude::*;
use pw_kern::profil::Profil;
use pw_kern::store;
use pw_kern::typen::Sprecher;

use super::figur::Fernseher;
use crate::desktop::Desktop;
use crate::profile::VollbildKnopf;

#[component]
pub fn FreiUeben(profil: Memo<Profil>, on_uebersicht: Callback<()>) -> impl IntoView {
    store::load_default_fs();
    store::set_doppelklick_ms(profil.with_untracked(|p| p.doppelklick_ms));
    view! {
        <div class="pw-lektion">
            <div class="pw-desk">
                <Desktop />
            </div>
            <aside class="pw-panel">
                <div class="pw-who-fig">
                    <Fernseher figur=Sprecher::Ilona breite=150 />
                </div>
                <div class="pw-bubble">"Hier kannst du frei üben. Probier aus, was du möchtest."</div>
                <div class="pw-spacer" />
                <div class="pw-actions">
                    <button class="pw-btn pw-sec" on:click=move |_| on_uebersicht.run(())>
                        "Zur Übersicht"
                    </button>
                    <VollbildKnopf klasse="pw-btn pw-sec pw-klein" />
                </div>
            </aside>
        </div>
    }
}
