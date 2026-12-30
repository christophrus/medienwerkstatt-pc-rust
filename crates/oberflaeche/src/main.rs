//! Oberfläche der PC-Werkstatt.

mod app;
mod buehnen;
mod desktop;
mod helfer;
mod menue;
mod plattform;
mod profile;
mod tutor;
mod zustand;

use leptos::mount::mount_to;
use leptos::prelude::document;
use wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();
    plattform::starte();
    zustand::verbinde();
    tutor::sprache::starte();
    tutor::zeiger::starte();
    let wurzel = document().get_element_by_id("root").expect("index.html hat #root").unchecked_into();
    // `nur-desktop` zeigt nur den simulierten Desktop (zum Testen ohne Tutor).
    if plattform::startparameter().contains("nur-desktop") {
        pw_kern::store::load_default_fs();
        mount_to(wurzel, desktop::Desktop).forget();
    } else {
        mount_to(wurzel, app::App).forget();
    }
}
