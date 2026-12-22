//! Fotos: kleine Galerie mit gezeichneten „Fotos“ vom Sommerfest. Klick vergrößert.

use leptos::prelude::*;

use super::foto_szenen::FOTOS;
use super::rahmen::Fensterrahmen;
use super::symbole as s;

fn bild(nr: usize, klasse: &'static str) -> impl IntoView {
    let (titel, szene) = FOTOS[nr];
    view! {
        <svg
            class=klasse
            viewBox="0 0 320 200"
            preserveAspectRatio="xMidYMid slice"
            role="img"
            aria-label=titel
            inner_html=szene
        />
    }
}

#[component]
pub fn Fotos() -> impl IntoView {
    let offen = RwSignal::new(None::<usize>);
    let n = FOTOS.len();
    let titel = Signal::derive(move || match offen.get() {
        Some(i) => format!("{} – Fotos", FOTOS[i].0),
        None => "Fotos".into(),
    });

    let galerie = move || {
        view! {
            <div class="w11-fotos-galerie" data-tutor="fotos-galerie">
                <div class="w11-fotos-kopf">{format!("Sommerfest · {n} Fotos")}</div>
                <div class="w11-fotos-raster">
                    {(0..n)
                        .map(|i| {
                            let titel = FOTOS[i].0;
                            view! {
                                <button
                                    type="button"
                                    class="w11-foto-kachel"
                                    data-tutor=format!("foto:{titel}")
                                    title=titel
                                    on:click=move |_| offen.set(Some(i))
                                >
                                    {bild(i, "w11-foto-bild")}
                                    <span>{titel}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        }
    };
    let gross = move |i: usize| {
        view! {
            <div class="w11-fotos-gross">
                <div class="w11-fotos-leiste">
                    <button type="button" class="w11-btn" on:click=move |_| offen.set(None)>
                        {s::CHEVRON_LEFT.bild(18)}
                        " Alle Fotos"
                    </button>
                    <span>{FOTOS[i].0}</span>
                </div>
                <div class="w11-fotos-buehne">
                    <button
                        type="button"
                        class="w11-navbtn"
                        aria-label="Voriges Foto"
                        on:click=move |_| offen.set(Some((i + n - 1) % n))
                    >
                        {s::CHEVRON_LEFT.bild(22)}
                    </button>
                    {bild(i, "w11-foto-gross")}
                    <button
                        type="button"
                        class="w11-navbtn"
                        aria-label="Nächstes Foto"
                        on:click=move |_| offen.set(Some((i + 1) % n))
                    >
                        {s::CHEVRON_RIGHT.bild(22)}
                    </button>
                </div>
            </div>
        }
    };

    view! {
        <Fensterrahmen name="Fotos" titel=titel klasse="w11-window--fotos" symbol=|| s::FOTOS.bild(20)>
            {move || match offen.get() {
                None => galerie().into_any(),
                Some(i) => gross(i).into_any(),
            }}
        </Fensterrahmen>
    }
}
