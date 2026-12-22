//! Verbindet den Kern mit der Oberfläche: Der Desktop-Zustand und die Profile werden hier beobachtbar.

use std::sync::LazyLock;

use leptos::prelude::*;
use pw_kern::profil::{self, ImportErgebnis, Profil};
use pw_kern::store;
use pw_kern::typen::State;

// ---------- Desktop ----------

static GEAENDERT: LazyLock<ArcTrigger> = LazyLock::new(ArcTrigger::new);

/// Einmal beim Programmstart aufrufen.
pub fn verbinde() {
    store::beobachte(|| GEAENDERT.notify());
}

/// Ausschnitt aus dem Desktop-Zustand. Meldet sich nur, wenn sich genau dieser Ausschnitt ändert.
pub fn waehle<T: PartialEq + Send + Sync + 'static>(f: impl Fn(&State) -> T + Send + Sync + 'static) -> Memo<T> {
    Memo::new(move |_| {
        GEAENDERT.track();
        store::mit(&f)
    })
}

// ---------- Profile: lokal gespeichert (localStorage), kein Passwort ----------

const SCHLUESSEL: &str = "pw-profile-v1";

fn speicher() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

static PROFILE: LazyLock<ArcRwSignal<Vec<Profil>>> = LazyLock::new(|| {
    let roh = speicher().and_then(|s| s.get_item(SCHLUESSEL).ok().flatten());
    ArcRwSignal::new(roh.map(|r| profil::lies_liste(&r)).unwrap_or_default())
});

fn aendere_liste<T>(f: impl FnOnce(&mut Vec<Profil>) -> T) -> T {
    let mut liste = PROFILE.get_untracked();
    let ergebnis = f(&mut liste);
    if liste != PROFILE.get_untracked() {
        // Geht das Speichern nicht (z. B. gesperrt), bleibt das Profil bis zum Beenden.
        if let Some(s) = speicher() {
            let _ = s.set_item(SCHLUESSEL, &serde_json::to_string(&liste).unwrap_or_default());
        }
        PROFILE.set(liste);
    }
    ergebnis
}

pub fn alle_profile() -> Vec<Profil> {
    PROFILE.get()
}

/// Das gewählte Profil. Wird es gelöscht, bleibt der letzte Stand stehen, bis die Ansicht weg ist.
pub fn gewaehltes_profil(id: RwSignal<Option<String>>) -> Memo<Profil> {
    Memo::new(move |alt: Option<&Profil>| {
        let neu = PROFILE.with(|l| id.with(|id| l.iter().find(|p| Some(&p.id) == id.as_ref()).cloned()));
        neu.or_else(|| alt.cloned()).unwrap_or_else(|| Profil::neu(String::new(), "", profil::SYMBOLE[0]))
    })
}

pub fn profil_vorhanden(id: &str) -> bool {
    PROFILE.with(|l| l.iter().any(|p| p.id == id))
}

pub fn lege_profil_an(name: &str, symbol: &str) -> Profil {
    let zufall = (js_sys::Math::random() * 1_679_616.0) as u64;
    let id = format!("p{:x}{zufall:04x}", js_sys::Date::now() as u64);
    let p = Profil::neu(id, name, symbol);
    aendere_liste(|l| l.push(p.clone()));
    p
}

pub fn aendere_profil(id: &str, f: impl FnOnce(&mut Profil)) {
    aendere_liste(|l| {
        if let Some(p) = l.iter_mut().find(|p| p.id == id) {
            f(p);
        }
    });
}

pub fn loesche_profil(id: &str) {
    aendere_liste(|l| l.retain(|p| p.id != id));
}

fn dazu(liste: &mut Vec<String>, x: &str) {
    if !liste.iter().any(|y| y == x) {
        liste.push(x.into());
    }
}

pub fn markiere_erledigt(id: &str, lektion: &str) {
    aendere_profil(id, |p| dazu(&mut p.erledigt, lektion));
}

pub fn merke_letzte(id: &str, lektion: &str) {
    aendere_profil(id, |p| p.letzte_lektion = Some(lektion.into()));
}

pub fn beginne_quest(id: &str, quest: &str) {
    aendere_profil(id, |p| dazu(&mut p.begonnene_quests, quest));
}

pub fn importiere_profil(inhalt: &str) -> ImportErgebnis {
    aendere_liste(|l| profil::importiere(l, inhalt))
}
