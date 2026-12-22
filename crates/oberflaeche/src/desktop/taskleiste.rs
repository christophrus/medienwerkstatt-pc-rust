//! Taskleiste unten: Start, offene Programme (Strich darunter, aktives hervorgehoben), Uhr.

use leptos::prelude::*;
use pw_kern::store::{self, emit};
use pw_kern::typen::Ereignis;

use super::symbole as s;
use super::zeichnen::programm_symbol;
use crate::helfer::alle_ms;
use crate::zustand::waehle;

/// Uhrzeit und Datum, wie in Deutschland üblich
fn uhr() -> (String, String) {
    let d = js_sys::Date::new_0();
    (
        format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
        format!("{:02}.{:02}.{}", d.get_date(), d.get_month() + 1, d.get_full_year()),
    )
}

#[component]
pub fn Taskleiste() -> impl IntoView {
    // Explorer ist angeheftet (immer da); weitere Programme erscheinen, solange sie offen sind.
    let programme = waehle(|s| {
        let weitere = s.fenster.keys().filter(|n| *n != "Explorer").cloned();
        std::iter::once("Explorer".to_string()).chain(weitere).collect::<Vec<_>>()
    });
    let start_offen = waehle(|s| s.startmenue);
    let zeit = RwSignal::new(uhr());
    alle_ms(10_000, move || zeit.set(uhr()));

    view! {
        <div
            class="w11-taskbar"
            data-tutor="taskleiste"
            on:contextmenu=|e| e.prevent_default()
            on:mouseenter=|_| emit(Ereignis::gezeigt("taskleiste"))
        >
            <div class="w11-taskbar-center">
                <button
                    type="button"
                    class=move || if start_offen.get() { "w11-taskbtn w11-taskbtn--active" } else { "w11-taskbtn" }
                    data-tutor="startknopf"
                    title="Start"
                    aria-label="Start"
                    aria-expanded=move || start_offen.get().to_string()
                    on:mouseenter=|_| emit(Ereignis::gezeigt("startknopf"))
                    on:click=|e| {
                        e.stop_propagation();
                        store::toggle_startmenue();
                    }
                >
                    {s::START.bild(28)}
                </button>
                <For
                    each=move || programme.get()
                    key=String::clone
                    children=|name| view! { <Programm name=name /> }
                />
            </div>
            <div
                class="w11-clock"
                data-tutor="uhr"
                title=move || zeit.get().1
                on:mouseenter=|_| emit(Ereignis::gezeigt("uhr"))
            >
                <span>{move || zeit.get().0}</span>
                <span>{move || zeit.get().1}</span>
            </div>
        </div>
    }
}

#[component]
fn Programm(name: String) -> impl IntoView {
    let (a, b, k) = (name.clone(), name.clone(), name.clone());
    let offen = waehle(move |s| s.programm_ist_offen(&a));
    let aktiv = waehle(move |s| s.aktives_fenster() == Some(b.as_str()));
    let klasse = move || {
        format!(
            "w11-taskbtn{}{}",
            if offen.get() { " w11-taskbtn--open" } else { "" },
            if aktiv.get() { " w11-taskbtn--active" } else { "" },
        )
    };
    view! {
        <button
            type="button"
            class=klasse
            data-tutor=format!("taskleiste:{name}")
            title=name.clone()
            aria-label=name.clone()
            on:click=move |_| store::taskbar_click(&k)
        >
            {(name == "Explorer").then(|| view! { <span class="w11-alias" data-tutor="taskleiste:explorer" /> })}
            {programm_symbol(&name).bild(30)}
        </button>
    }
}
