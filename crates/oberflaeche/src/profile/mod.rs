//! Profile wählen, anlegen, einstellen und auf einen anderen PC mitnehmen.

use leptos::html::Input;
use leptos::prelude::*;
use pw_kern::profil::{ImportErgebnis, NAME_MAX, Profil, SYMBOLE};
use pw_kern::sprechtexte::AUFNAHMEN;
use pw_kern::store;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use crate::helfer::fokus_am_anfang;
use crate::plattform::{neue_version, setze_vollbild, speichere_download, starte_neu, version};
use crate::zustand::{aendere_profil, alle_profile, importiere_profil, lege_profil_an, loesche_profil};

/// Fußzeile mit Namensnennung (Bedingung von ElevenLabs im kostenlosen Tarif)
#[component]
pub fn Fusszeile() -> impl IntoView {
    let stimmen = if AUFNAHMEN.is_empty() { "" } else { " · Stimmen: elevenlabs.io" };
    let version = || version().map(|v| format!(" · Version {v}"));
    // Für die Betreuung: Hier muss die Datei von Hand ausgetauscht werden.
    let geht_nicht = || {
        neue_version().filter(|n| !n.bereit).map(|n| format!(" · Neue Version {} ließ sich nicht einrichten", n.version))
    };
    view! { <p class="pw-footer">"PC-Werkstatt · Prototyp" {version} {geht_nicht} {stimmen}</p> }
}

/// Nur auf dem Startbildschirm, damit niemand mitten in einer Übung gestört wird
#[component]
fn NeueVersion() -> impl IntoView {
    move || {
        neue_version().filter(|n| n.bereit).map(|_| {
            view! {
                <div class="pw-neu" role="status">
                    <p>
                        <b>"Es gibt eine neue Version der PC-Werkstatt."</b>
                        <br />
                        "Sie kommt beim nächsten Start von selbst. Du kannst auch gleich neu starten."
                    </p>
                    <button class="pw-btn pw-sec pw-small" on:click=|_| starte_neu()>
                        "Jetzt neu starten"
                    </button>
                </div>
            }
        })
    }
}

// ---------- Profil mitnehmen (Export und Import) ----------

/// Heutiges Datum als JJJJ-MM-TT
fn heute() -> String {
    let d = js_sys::Date::new_0();
    format!("{}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}

/// Knopf, der eine Profil-Datei auswählen lässt und sie übernimmt. Danach steht in `meldung`, was passiert ist.
#[component]
fn ImportKnopf(klasse: &'static str, wo: &'static str, meldung: RwSignal<String>) -> impl IntoView {
    let feld = NodeRef::<Input>::new();
    let lies = move |_| {
        let Some(el) = feld.get_untracked() else { return };
        let Some(datei) = el.files().and_then(|f| f.item(0)) else { return };
        el.set_value("");
        spawn_local(async move {
            let inhalt = JsFuture::from(datei.text()).await.ok().and_then(|t| t.as_string());
            let ergebnis = inhalt.map_or(ImportErgebnis::Fehler, |t| importiere_profil(&t));
            meldung.set(import_meldung(&ergebnis, wo));
        });
    };
    view! {
        <button
            class=klasse
            on:click=move |_| {
                if let Some(el) = feld.get_untracked() {
                    el.click();
                }
            }
        >
            "Profil importieren …"
        </button>
        <input node_ref=feld type="file" accept=".json,application/json" hidden on:change=lies />
    }
}

fn import_meldung(e: &ImportErgebnis, wo: &str) -> String {
    match e {
        ImportErgebnis::Fehler => "Das hat nicht geklappt. In dieser Datei ist kein Profil. Such eine Datei aus, die mit „PC-Werkstatt Profil“ anfängt.".into(),
        ImportErgebnis::Neu(p) => format!("Das Profil „{}“ ist jetzt auf diesem Computer. {wo}", p.name),
        ImportErgebnis::Ergaenzt(p) => format!("Das Profil „{}“ war schon da. Der Lernstand aus der Datei ist dazugekommen.", p.name),
        ImportErgebnis::Unveraendert(p) => format!("Das Profil „{}“ ist schon auf diesem Computer. In der Datei war nichts Neues.", p.name),
    }
}

/// Meldung, oder `sonst`, solange es keine gibt
fn oder(meldung: RwSignal<String>, sonst: &'static str) -> impl Fn() -> String {
    move || meldung.with(|m| if m.is_empty() { sonst.into() } else { m.clone() })
}

// ---------- Startbildschirm ----------

#[component]
pub fn ProfilWahl(on_wahl: Callback<Profil>, on_neu: Callback<()>) -> impl IntoView {
    let meldung = RwSignal::new(String::new());
    let begruessung = || {
        if alle_profile().is_empty() {
            "Hier lernst du in Ruhe den Umgang mit dem Computer."
        } else {
            "Wer bist du? Such dein Bild aus."
        }
    };
    let kacheln = move || {
        alle_profile()
            .into_iter()
            .map(|p| {
                let (symbol, name) = (p.symbol.clone(), p.name.clone());
                view! {
                    <button class="pw-tile" on:click=move |_| on_wahl.run(p.clone())>
                        <span class="pw-sym">{symbol}</span>
                        <span>{name}</span>
                    </button>
                }
            })
            .collect_view()
    };
    view! {
        <div class="pw-scroll">
            <div class="pw-page">
                <h1 class="pw-h1">"Willkommen in der PC-Werkstatt"</h1>
                <p class="pw-lead">{begruessung}</p>
                <div class="pw-tiles">
                    {kacheln} <button class="pw-tile pw-new" on:click=move |_| on_neu.run(())>
                        <span class="pw-sym">"➕"</span>
                        <span>"Neu hier? Profil anlegen"</span>
                    </button>
                </div>
                // Unter den Bildern: Taucht der Hinweis auf, verrutscht beim Klicken nichts.
                <NeueVersion />
                <div class="pw-mitnehmen">
                    <ImportKnopf klasse="pw-btn pw-sec pw-small" wo="Klick oben auf dein Bild." meldung=meldung />
                    <p class="pw-hint" role="status">
                        {oder(
                            meldung,
                            "Du hast schon ein Profil auf einem anderen Computer? Hier kannst du es holen.",
                        )}
                    </p>
                </div>
                <Fusszeile />
            </div>
        </div>
    }
}

// ---------- Assistent ----------

#[component]
pub fn ProfilAssistent(on_fertig: Callback<Profil>, on_abbruch: Callback<()>) -> impl IntoView {
    let beim_bild = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let symbol = RwSignal::new(SYMBOLE[0]);
    let kann_weiter = Memo::new(move |_| beim_bild.get() || name.with(|n| !n.trim().is_empty()));

    let weiter = move || {
        if !kann_weiter.get_untracked() {
        } else if beim_bild.get_untracked() {
            on_fertig.run(lege_profil_an(name.get_untracked().trim(), symbol.get_untracked()));
        } else {
            beim_bild.set(true);
        }
    };
    let zurueck = move |_| {
        if beim_bild.get_untracked() {
            beim_bild.set(false);
        } else {
            on_abbruch.run(());
        }
    };

    let name_seite = move || {
        let feld = NodeRef::<Input>::new();
        fokus_am_anfang(feld);
        view! {
            <h1 class="pw-h1">"Wie heißt du?"</h1>
            <p class="pw-lead">"Du kannst auch einen Spitznamen nehmen."</p>
            <input
                node_ref=feld
                class="pw-input"
                autocomplete="off"
                maxlength=NAME_MAX.to_string()
                placeholder="Name oder Spitzname"
                aria-label="Name oder Spitzname"
                prop:value=move || name.get()
                on:input=move |e| name.set(event_target_value(&e))
                on:keydown=move |e| {
                    if e.key() == "Enter" {
                        weiter();
                    }
                }
            />
            <p class="pw-hint">
                {move || if kann_weiter.get() { "" } else { "Schreib deinen Namen in das Feld." }}
            </p>
            <p class="pw-betreuung">
                "Das erste Mal am besten zusammen mit einer Betreuerin oder einem Betreuer."
            </p>
        }
    };
    let bild_seite = move || {
        view! {
            <h1 class="pw-h1">"Such dir ein Bild aus"</h1>
            <p class="pw-lead">"Damit erkennst du dein Profil wieder."</p>
            <div class="pw-symbols">
                {SYMBOLE
                    .map(|s| {
                        view! {
                            <button
                                class=move || if symbol.get() == s { "pw-symbol pw-sel" } else { "pw-symbol" }
                                aria-pressed=move || (symbol.get() == s).to_string()
                                on:click=move |_| symbol.set(s)
                            >
                                {s}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        }
    };

    view! {
        <div class="pw-scroll">
            <div class="pw-center">
                <div
                    class="pw-steps"
                    aria-label=move || format!("Schritt {} von 2", if beim_bild.get() { 2 } else { 1 })
                >
                    <span class="pw-step-dot pw-on" />
                    <span class=move || if beim_bild.get() { "pw-step-dot pw-on" } else { "pw-step-dot" } />
                </div>
                {move || if beim_bild.get() { bild_seite().into_any() } else { name_seite().into_any() }}
                <div class="pw-row">
                    <button class="pw-btn pw-sec" on:click=zurueck>
                        "Zurück"
                    </button>
                    <button class="pw-btn" disabled=move || !kann_weiter.get() on:click=move |_| weiter()>
                        {move || if beim_bild.get() { "Fertig" } else { "Weiter" }}
                    </button>
                </div>
            </div>
        </div>
    }
}

// ---------- Einstellungen ----------

/// Reihe von Knöpfen, von denen genau einer gilt
fn auswahl<T: PartialEq + Copy + Send + Sync + 'static, const N: usize>(
    wert: Memo<T>,
    optionen: [(T, &'static str); N],
    on_wahl: impl Fn(T) + Copy + 'static,
) -> impl IntoView {
    view! {
        <div class="pw-seg">
            {optionen
                .map(|(v, name)| {
                    view! {
                        <button
                            class=move || if wert.get() == v { "pw-sel" } else { "" }
                            aria-pressed=move || (wert.get() == v).to_string()
                            on:click=move |_| on_wahl(v)
                        >
                            {name}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

const AN_AUS: [(bool, &str); 2] = [(true, "An"), (false, "Aus")];

#[component]
pub fn Einstellungen(profil: Memo<Profil>, on_zu: Callback<()>, on_geloescht: Callback<()>) -> impl IntoView {
    let frage = RwSignal::new(false);
    let meldung = RwSignal::new(String::new());
    let id = move || profil.with_untracked(|p| p.id.clone());
    let exportiere = move |_| {
        let (name, inhalt) = profil.with_untracked(|p| p.als_datei(&heute()));
        spawn_local(async move {
            let text = if speichere_download(name, inhalt).await {
                "Dein Profil ist jetzt als Datei im Ordner „Downloads“. Kopiere sie zum Beispiel auf einen USB-Stick. Am anderen Computer klickst du auf „Profil importieren“."
            } else {
                "Das hat nicht geklappt. Die Datei konnte nicht im Ordner „Downloads“ gespeichert werden."
            };
            meldung.set(text.into());
        });
    };
    let loeschen = move || {
        if !frage.get() {
            return view! {
                <button class="pw-btn pw-sec pw-small pw-danger" on:click=move |_| frage.set(true)>
                    "Profil löschen …"
                </button>
            }
            .into_any();
        }
        let name = profil.with(|p| p.name.clone());
        view! {
            <div>
                <p style="margin:0 0 10px">
                    {format!("Möchtest du das Profil „{name}“ wirklich löschen? Dein Lernpass geht dann verloren.")}
                </p>
                <div class="pw-seg">
                    <button on:click=move |_| frage.set(false)>"Nein, behalten"</button>
                    <button
                        class="pw-danger"
                        on:click=move |_| {
                            loesche_profil(&id());
                            on_geloescht.run(());
                        }
                    >
                        "Ja, löschen"
                    </button>
                </div>
            </div>
        }
        .into_any()
    };

    view! {
        <div class="pw-modal-bg" role="dialog" aria-modal="true" aria-label="Einstellungen">
            <div class="pw-modal">
                <h1 class="pw-h1" style="font-size:28px">"Einstellungen"</h1>
                <div class="pw-set-row">
                    <h3>"Vorlesen"</h3>
                    {auswahl(
                        Memo::new(move |_| profil.with(|p| p.sprache)),
                        AN_AUS,
                        move |v| aendere_profil(&id(), |p| p.sprache = v),
                    )}
                </div>
                <div class="pw-set-row">
                    <h3>"Doppelklick-Tempo"</h3>
                    {auswahl(
                        Memo::new(move |_| profil.with(|p| p.doppelklick_ms)),
                        [(600, "Normal"), (900, "Langsam"), (1300, "Sehr langsam")],
                        move |v| {
                            aendere_profil(&id(), |p| p.doppelklick_ms = v);
                            store::set_doppelklick_ms(v); // gilt sofort, auch mitten in einer Übung
                        },
                    )}
                    <p class="pw-hint">
                        "Bei „Sehr langsam“ darfst du dir beim zweiten Klick viel Zeit lassen."
                    </p>
                </div>

                <div class="pw-set-row">
                    <h3>"Vollbild"</h3>
                    {auswahl(
                        Memo::new(move |_| profil.with(|p| p.vollbild)),
                        AN_AUS,
                        move |v| {
                            aendere_profil(&id(), |p| p.vollbild = v);
                            setze_vollbild(v);
                        },
                    )}
                    <p class="pw-hint">
                        "Bei „Aus“ läuft die PC-Werkstatt in einem Fenster, sobald du dein Profil anklickst."
                    </p>
                </div>

                <div class="pw-set-row">
                    <h3>"Profil auf einen anderen Computer mitnehmen"</h3>
                    <div class="pw-seg">
                        <button on:click=exportiere>"Profil exportieren"</button>
                        <ImportKnopf klasse="" wo="Du findest es über „Profil wechseln“." meldung=meldung />
                    </div>
                    <p class="pw-hint" role="status">
                        {oder(
                            meldung,
                            "Exportieren speichert dein Profil mit deinem Lernpass als Datei. Importieren holt ein Profil aus so einer Datei.",
                        )}
                    </p>
                </div>

                <div class="pw-set-row">
                    <h3>"Profil löschen"</h3>
                    {loeschen}
                </div>

                <div class="pw-row">
                    <button class="pw-btn" on:click=move |_| on_zu.run(())>
                        "Fertig"
                    </button>
                </div>
            </div>
        </div>
    }
}
