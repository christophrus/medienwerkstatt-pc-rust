//! Editor (Notepad im Windows-11-Look). Das Menü „Datei“ kann Speichern und Speichern unter;
//! „Bearbeiten“ und „Ansicht“ sind nur Optik.

use leptos::prelude::*;
use pw_kern::store::{self, emit, mit};
use pw_kern::typen::{Ereignis, EreignisTyp, State};
use web_sys::{KeyboardEvent, PointerEvent};

use super::rahmen::Fensterrahmen;
use super::symbole as s;
use crate::helfer::{lausche_hier, trifft};
use crate::zustand::waehle;

/// Strg+S? Das soll nie der eingebaute Browser bekommen.
pub fn ist_strg_s(e: &KeyboardEvent) -> bool {
    (e.ctrl_key() || e.meta_key()) && e.key().eq_ignore_ascii_case("s")
}

pub fn datei_name(s: &State) -> Option<String> {
    s.editor_datei().map(|n| n.name.clone())
}

#[component]
pub fn Editor() -> impl IntoView {
    let text = waehle(|s| s.editor.text.clone());
    let titel = waehle(|s| {
        let datei = datei_name(s);
        let stern = if datei.is_some() && s.editor_geaendert() { "*" } else { "" };
        format!("{stern}{} – Editor", datei.as_deref().unwrap_or("Unbenannt"))
    });
    let menue = RwSignal::new(false);
    // Menü schließt bei Klick irgendwo anders
    lausche_hier(&window(), "pointerdown", true, move |e: PointerEvent| {
        if menue.get_untracked() && !trifft(&e, ".w11-menubar-datei") {
            menue.set(false);
        }
    });

    let status = move || {
        text.with(|t| {
            let zeile = t.split('\n').count();
            let spalte = t.rsplit('\n').next().unwrap_or("").encode_utf16().count() + 1;
            format!("Zeile {zeile}, Spalte {spalte}")
        })
    };
    let eintrag = move |tutor: &'static str, name: &'static str, tu: fn()| {
        view! {
            <button
                type="button"
                role="menuitem"
                class="w11-menu-item"
                data-tutor=tutor
                on:click=move |_| {
                    menue.set(false);
                    tu();
                }
            >
                <span class="w11-menu-item-label">{name}</span>
            </button>
        }
    };

    view! {
        <Fensterrahmen name="Editor" titel=titel klasse="w11-window--editor" symbol=|| s::EDITOR.bild(20)>
            <div class="w11-menubar">
                <div class="w11-menubar-datei">
                    <button
                        type="button"
                        class=move || {
                            if menue.get() { "w11-menubar-btn w11-menubar-btn--offen" } else { "w11-menubar-btn" }
                        }
                        data-tutor="editor-menue:datei"
                        on:click=move |_| {
                            let neu = !menue.get_untracked();
                            menue.set(neu);
                            if neu {
                                emit(Ereignis::neu(EreignisTyp::EditorMenueGeoeffnet));
                            }
                        }
                    >
                        "Datei"
                    </button>
                    {move || {
                        menue
                            .get()
                            .then(|| {
                                view! {
                                    <div class="w11-menu w11-editor-dateimenue" role="menu">
                                        {eintrag(
                                            "menue:speichern",
                                            "Speichern",
                                            || {
                                                store::speichere_editor(None);
                                            },
                                        )}
                                        {eintrag(
                                            "menue:speichern-unter",
                                            "Speichern unter …",
                                            || store::oeffne_speichern_unter(None),
                                        )}
                                    </div>
                                }
                            })
                    }}
                </div>
                <span aria-hidden="true">"Bearbeiten"</span>
                <span aria-hidden="true">"Ansicht"</span>
            </div>
            <textarea
                class="w11-editor-text"
                data-tutor="editor-textfeld"
                prop:value=move || text.get()
                placeholder="Hier tippen …"
                spellcheck="false"
                on:input=|e| store::set_editor_text(event_target_value(&e))
                on:keydown=|e| {
                    e.stop_propagation();
                    if ist_strg_s(&e) {
                        e.prevent_default();
                        store::speichere_editor(None);
                    } else if e.key() == "Enter" && mit(State::text_fertig) {
                        emit(Ereignis::text(mit(|s| s.editor.text.clone())));
                    }
                }
            />
            <div class="w11-statusbar w11-editor-status">
                <span>{status}</span>
                <span>"100 %"</span>
                <span>"Windows (CRLF)"</span>
                <span>"UTF-8"</span>
            </div>
        </Fensterrahmen>
    }
}
