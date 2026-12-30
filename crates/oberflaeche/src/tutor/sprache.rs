//! Vorlesen. Alles läuft über [`sprich`]: Gibt es eine fertige Aufnahme, wird sie abgespielt,
//! sonst spricht die Computerstimme von Windows.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use js_sys::Date;
use leptos::prelude::*;
use pw_kern::quests::fuelle;
use pw_kern::sprechtexte::AUFNAHMEN;
use pw_kern::typen::Sprecher;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    Event, HtmlAudioElement, SpeechSynthesis, SpeechSynthesisErrorCode, SpeechSynthesisErrorEvent, SpeechSynthesisEvent,
    SpeechSynthesisUtterance, SpeechSynthesisVoice,
};

use crate::helfer::{Lauscher, Wecker, lausche};

const WEIBLICH: [&str; 11] = [
    "katja", "hedda", "vicki", "marlene", "anna", "petra", "amala", "seraphina", "google deutsch", "female", "weiblich",
];
const MAENNLICH: [&str; 8] = ["stefan", "conrad", "hans", "markus", "killian", "florian", "male", "männlich"];

/// Direkt nach `cancel()` verschluckt der Browser manchmal den nächsten Satz. So lange warten wir danach.
const ABBRUCH_PAUSE_MS: f64 = 200.0;

/// Wird genau einmal gerufen; `true` = es wurde wirklich gesprochen
type AmEnde = Box<dyn FnOnce(bool)>;

#[derive(Default)]
struct Zentrale {
    /// Nummer des neuesten Sprechwunschs. Alles, was zu einem älteren gehört, verstummt.
    auftrag: Cell<u32>,
    stimmen_geladen: Cell<bool>,
    wartende: RefCell<Vec<Box<dyn FnOnce()>>>,
    letzter_abbruch: Cell<f64>,
    sicherheit: Wecker,
    anlauf: Wecker,
    beobachter: Cell<Option<IntervalHandle>>,
    /// Aufnahme, die gerade läuft
    ton: RefCell<Option<(HtmlAudioElement, Vec<Lauscher>)>>,
    /// Satz der Computerstimme. Festhalten, sonst räumt der Browser ihn weg und meldet nie ein Ende.
    satz: RefCell<Option<(SpeechSynthesisUtterance, Vec<Lauscher>)>>,
    /// Name aus dem Profil: Texte mit {name} kommen hier schon gefüllt an, die Aufnahme sagt den Namen nicht.
    name: RefCell<String>,
    /// Wie weit der aktuelle Text ist (0 bis 1)
    stand: RefCell<Option<Box<dyn Fn() -> f64>>>,
}

thread_local! {
    static Z: Zentrale = Zentrale::default();
}

fn synth() -> Option<SpeechSynthesis> {
    js_sys::Reflect::has(&window(), &"speechSynthesis".into()).ok().filter(|da| *da)?;
    window().speech_synthesis().ok()
}

fn ist_aktuell(auftrag: u32) -> bool {
    Z.with(|z| z.auftrag.get() == auftrag)
}

fn neuer_auftrag() -> u32 {
    Z.with(|z| {
        z.auftrag.set(z.auftrag.get().wrapping_add(1));
        z.sicherheit.halt();
        z.anlauf.halt();
        halte_beobachter(z);
        z.auftrag.get()
    })
}

fn halte_beobachter(z: &Zentrale) {
    if let Some(b) = z.beobachter.take() {
        b.clear();
    }
}

pub fn setze_name(name: &str) {
    Z.with(|z| z.name.replace(name.into()));
}

// ---------- Spricht gerade jemand? (damit die Übungsfläche erst danach frei wird) ----------

static SPRICHT: LazyLock<ArcRwSignal<bool>> = LazyLock::new(|| ArcRwSignal::new(false));

pub fn spricht_gerade() -> bool {
    SPRICHT.get()
}

fn setze_spricht(wert: bool) {
    if SPRICHT.get_untracked() != wert {
        SPRICHT.set(wert);
    }
}

/// Wie weit der aktuelle Text ist (0 bis 1), für den Balken auf der gesperrten Übungsfläche
pub fn sprech_stand() -> f64 {
    Z.with(|z| z.stand.borrow().as_ref().map_or(0.0, |f| f()))
}

fn setze_stand(f: impl Fn() -> f64 + 'static) {
    drop(Z.with(|z| z.stand.replace(Some(Box::new(f)))));
}

// ---------- Protokoll (zum Nachsehen, wenn die Stimme hakt: Startparameter --sprachlog) ----------

#[derive(Clone)]
pub struct Eintrag {
    pub ms: f64,
    pub was: String,
    pub text: String,
}

static PROTOKOLL: LazyLock<ArcRwSignal<Vec<Eintrag>>> = LazyLock::new(|| ArcRwSignal::new(vec![]));
static BEGINN: LazyLock<f64> = LazyLock::new(Date::now);

fn protokoll(was: impl Into<String>, text: &str) {
    let e = Eintrag { ms: Date::now() - *BEGINN, was: was.into(), text: text.into() };
    PROTOKOLL.update(|l| {
        if l.len() >= 60 {
            l.remove(0);
        }
        l.push(e);
    });
}

pub fn protokoll_eintraege() -> Vec<Eintrag> {
    PROTOKOLL.get()
}

// ---------- Stimmen ----------

fn stimmen() -> Vec<SpeechSynthesisVoice> {
    let alle = synth().map(|s| s.get_voices()).unwrap_or_default();
    alle.iter().map(JsCast::unchecked_into).collect()
}

fn waehle_stimme(figur: Sprecher) -> (Option<SpeechSynthesisVoice>, f32) {
    let de: Vec<_> = stimmen().into_iter().filter(|v| v.lang().to_lowercase().starts_with("de")).collect();
    let passt = |v: &SpeechSynthesisVoice, liste: &[&str]| {
        let name = v.name().to_lowercase();
        liste.iter().any(|n| name.contains(n))
    };
    let (gewuenscht, gegenteil): (&[&str], &[&str]) = match figur {
        Sprecher::Ilona => (&WEIBLICH, &MAENNLICH),
        Sprecher::Klaus => (&MAENNLICH, &WEIBLICH),
    };
    let ist_de = |v: &SpeechSynthesisVoice| v.lang() == "de-DE";
    let treffer = de
        .iter()
        .find(|v| passt(v, gewuenscht) && ist_de(v))
        .or_else(|| de.iter().find(|v| passt(v, gewuenscht)))
        .or_else(|| de.iter().find(|v| !passt(v, gegenteil) && ist_de(v)))
        .or(de.first());
    // Gibt es nur eine Stimme, unterscheiden wir die Figuren über die Tonhöhe.
    let hoehe = match (treffer, figur) {
        (Some(v), _) if passt(v, gewuenscht) => 1.0,
        (None, _) => 1.0,
        (_, Sprecher::Ilona) => 1.15,
        (_, Sprecher::Klaus) => 0.8,
    };
    (treffer.cloned(), hoehe)
}

fn stimmen_sind_da() {
    Z.with(|z| {
        z.stimmen_geladen.set(true);
        z.wartende.take()
    })
    .into_iter()
    .for_each(|f| f());
}

/// Die Stimmen kommen erst kurz nach dem Start. Wer vorher spricht, bekommt die falsche.
/// Deshalb wartet jede Ausgabe, bis sie da sind (höchstens 3 s nach dem Start). Einmal beim Programmstart aufrufen.
pub fn starte() {
    LazyLock::force(&BEGINN);
    let Some(s) = synth() else { return stimmen_sind_da() };
    if !stimmen().is_empty() {
        return stimmen_sind_da();
    }
    std::mem::forget(lausche(&s, "voiceschanged", false, |_: Event| {
        if !stimmen().is_empty() {
            stimmen_sind_da();
        }
    }));
    set_timeout(stimmen_sind_da, Duration::from_secs(3));
}

fn nach_den_stimmen(f: impl FnOnce() + 'static) {
    if Z.with(|z| z.stimmen_geladen.get()) {
        f();
    } else {
        Z.with(|z| z.wartende.borrow_mut().push(Box::new(f)));
        if !stimmen().is_empty() {
            stimmen_sind_da();
        }
    }
}

// ---------- Sprechen ----------

fn abbrechen() {
    let ton = Z.with(|z| z.ton.take());
    if let Some((audio, hoerer)) = ton {
        drop(hoerer);
        let _ = audio.pause();
    }
    drop(Z.with(|z| z.satz.take()));
    let Some(s) = synth() else { return };
    if s.speaking() || s.pending() || s.paused() {
        protokoll("cancel", &format!("speaking={} pending={} paused={}", s.speaking(), s.pending(), s.paused()));
        s.cancel();
        Z.with(|z| z.letzter_abbruch.set(Date::now()));
    }
}

pub fn stoppe() {
    neuer_auftrag();
    setze_spricht(false);
    abbrechen();
}

/// Nummer des neuesten Sprechwunschs, für [`stoppe_nur`]
pub fn auftrag() -> u32 {
    Z.with(|z| z.auftrag.get())
}

/// Verstummt nur, wenn seitdem niemand anderes etwas sagen wollte.
pub fn stoppe_nur(auftrag: u32) {
    if ist_aktuell(auftrag) {
        stoppe();
    }
}

/// Tonquellen für alle Teile, oder `None`, wenn auch nur einer fehlt (sonst wechselt mittendrin die Stimme).
fn finde_aufnahmen(teile: &[String], figur: Sprecher) -> Option<Vec<String>> {
    let name = Z.with(|z| z.name.borrow().clone());
    teile
        .iter()
        .map(|t| AUFNAHMEN.iter().find(|a| a.figur == figur && fuelle(&a.text, &name) == *t))
        .map(|a| a.map(|a| format!("stimmen/{}", a.datei)))
        .collect::<Option<Vec<_>>>()
        .filter(|l| !l.is_empty())
}

/// Liest Texte nacheinander mit der Stimme der Figur vor. Bricht vorherige Ausgabe ab.
pub fn sprich(teile: &[&str], figur: Sprecher) {
    sprich_mit(teile, figur, None);
}

/// `false`: Hier kann gar nichts gesprochen werden, `am_ende` kommt dann nie.
fn sprich_mit(teile: &[&str], figur: Sprecher, am_ende: Option<AmEnde>) -> bool {
    let teile: Vec<String> = teile.iter().filter(|t| !t.is_empty()).map(|t| t.to_string()).collect();
    let text = teile.join(" ");
    let mein = neuer_auftrag();
    protokoll(format!("gewünscht ({})", figur.id()), &kurz(&text));
    let quellen = finde_aufnahmen(&teile, figur);
    if text.is_empty() || (quellen.is_none() && synth().is_none()) {
        return false;
    }
    abbrechen();
    setze_stand(|| 0.0);
    // Schon sperren, solange die Stimmen laden – danach richtig sprechen.
    setze_spricht(true);
    let lauf = Rc::new(Lauf {
        kurz: kurz(&text),
        geduld_ms: text.chars().count() as u32 * 130 + 6000,
        text,
        figur,
        mein,
        gestartet: Cell::new(false),
        beendet: Cell::new(false),
        am_ende: RefCell::new(am_ende),
    });
    match quellen {
        Some(q) => lauf.spiele_ab(q),
        None => lauf.computerstimme(),
    }
    true
}

fn kurz(text: &str) -> String {
    text.chars().take(40).collect()
}

/// Ein Sprechwunsch, von einer Aufnahme oder von der Computerstimme gesprochen
struct Lauf {
    text: String,
    kurz: String,
    geduld_ms: u32,
    figur: Sprecher,
    mein: u32,
    gestartet: Cell<bool>,
    beendet: Cell<bool>,
    am_ende: RefCell<Option<AmEnde>>,
}

impl Lauf {
    fn melde_ende(&self) {
        setze_spricht(false);
        let f = self.am_ende.take();
        if let Some(f) = f {
            f(self.gestartet.get());
        }
    }

    // ---------- Fertige Aufnahmen ----------

    fn spiele_ab(self: Rc<Self>, quellen: Vec<String>) {
        let l = self.clone();
        Z.with(|z| z.sicherheit.stelle(self.geduld_ms, move || l.aufnahme_zu_ende("Sicherheitsnetz")));
        self.spiele_teil(Rc::new(quellen), 0);
    }

    fn spiele_teil(self: Rc<Self>, quellen: Rc<Vec<String>>, i: usize) {
        let Ok(audio) = HtmlAudioElement::new_with_src(&quellen[i]) else {
            return self.aufnahme_zu_ende("Fehler");
        };
        let n = quellen.len();
        let a = audio.clone();
        setze_stand(move || {
            let teil = if a.duration() > 0.0 { a.current_time() / a.duration() } else { 0.0 };
            (i as f64 + teil) / n as f64
        });
        let (l1, l2, l3, l4) = (self.clone(), self.clone(), self.clone(), self);
        let hoerer = vec![
            lausche(&audio, "playing", false, move |_: Event| {
                l1.gestartet.set(true);
                protokoll(format!("Aufnahme {} von {n}", i + 1), &l1.kurz);
            }),
            lausche(&audio, "ended", false, move |_: Event| {
                if i + 1 < n {
                    l2.clone().spiele_teil(quellen.clone(), i + 1);
                } else {
                    l2.clone().aufnahme_zu_ende("fertig");
                }
            }),
            lausche(&audio, "error", false, move |_: Event| l3.clone().aufnahme_zu_ende("Fehler")),
        ];
        let start = audio.play();
        let vorher = Z.with(|z| z.ton.replace(Some((audio.clone(), hoerer))));
        drop(vorher);
        spawn_local(async move {
            let klappt = match start {
                Ok(p) => JsFuture::from(p).await.is_ok(),
                Err(_) => false,
            };
            let noch_dran = Z.with(|z| z.ton.borrow().as_ref().is_some_and(|(t, _)| *t == audio));
            if !klappt && noch_dran {
                l4.aufnahme_zu_ende("nicht abspielbar");
            }
        });
    }

    /// Ging es gar nicht erst los, übernimmt die Computerstimme.
    fn aufnahme_zu_ende(self: Rc<Self>, grund: &str) {
        if !ist_aktuell(self.mein) || self.beendet.replace(true) {
            return;
        }
        Z.with(|z| z.sicherheit.halt());
        abbrechen();
        protokoll(format!("Aufnahme Ende ({grund})"), &self.kurz);
        if !self.gestartet.get() && synth().is_some() {
            self.beendet.set(false);
            self.computerstimme();
        } else {
            self.melde_ende();
        }
    }

    // ---------- Computerstimme ----------

    fn computerstimme(self: Rc<Self>) {
        nach_den_stimmen(move || {
            if ist_aktuell(self.mein) {
                // Direkt nach cancel() kurz warten
                let warte = Z.with(|z| z.letzter_abbruch.get()) + ABBRUCH_PAUSE_MS - Date::now();
                self.sprich_nach(warte.max(0.0) as u32, 0);
            }
        });
    }

    fn sprich_nach(self: Rc<Self>, ms: u32, versuch: u32) {
        if ms == 0 {
            self.sprich_jetzt(versuch);
        } else {
            Z.with(|z| z.anlauf.stelle(ms, move || self.sprich_jetzt(versuch)));
        }
    }

    fn sprich_jetzt(self: Rc<Self>, versuch: u32) {
        if !ist_aktuell(self.mein) || self.beendet.get() {
            return;
        }
        let Some(s) = synth() else { return };
        let Ok(u) = SpeechSynthesisUtterance::new_with_text(&self.text) else {
            return self.stimme_zu_ende("Fehler");
        };
        let (stimme, hoehe) = waehle_stimme(self.figur);
        u.set_lang("de-DE");
        u.set_voice(stimme.as_ref());
        u.set_rate(0.9);
        u.set_pitch(hoehe);
        let t0 = Date::now();
        // Manche Stimmen melden jedes Wort, sonst wird die Dauer geschätzt.
        let (beginn, zeichen) = (Rc::new(Cell::new(None::<f64>)), Rc::new(Cell::new(None::<u32>)));
        let (beginn1, zeichen1) = (beginn.clone(), zeichen.clone());
        let laenge = self.text.encode_utf16().count() as f64;
        setze_stand(move || match (beginn.get(), zeichen.get()) {
            (None, _) => 0.0,
            (_, Some(z)) => f64::from(z) / laenge,
            (Some(b), None) => ((Date::now() - b) / (laenge * 75.0)).min(0.95),
        });
        let (l1, l2, l3, l4, l5) = (self.clone(), self.clone(), self.clone(), self.clone(), self.clone());
        let hoerer = vec![
            lausche(&u, "start", false, move |_: Event| {
                l1.gestartet.set(true);
                beginn1.set(Some(Date::now()));
                protokoll(format!("Start nach {} ms", Date::now() - t0), &l1.kurz);
            }),
            lausche(&u, "boundary", false, move |e: SpeechSynthesisEvent| zeichen1.set(Some(e.char_index()))),
            lausche(&u, "end", false, move |_: Event| l2.stimme_zu_ende("Meldung")),
            lausche(&u, "error", false, move |e: SpeechSynthesisErrorEvent| {
                protokoll(format!("Fehler: {:?}", e.error()), &l3.kurz);
                if !matches!(e.error(), SpeechSynthesisErrorCode::Interrupted | SpeechSynthesisErrorCode::Canceled) {
                    l3.stimme_zu_ende("Fehler");
                }
            }),
        ];
        drop(Z.with(|z| z.satz.replace(Some((u.clone(), hoerer)))));

        // Im Zustand „angehalten“ kann der Browser hängen bleiben – dann spricht er erst viel später.
        if s.paused() {
            s.resume();
        }
        let name = stimme.map_or("Standardstimme".into(), |v| v.name());
        protokoll(format!("speak ({name}{})", if versuch > 0 { ", 2. Versuch" } else { "" }), &self.kurz);
        s.speak(&u);

        let beobachter = set_interval_with_handle(move || l4.sieh_nach(t0, versuch), Duration::from_millis(250));
        Z.with(|z| {
            halte_beobachter(z);
            z.beobachter.set(beobachter.ok());
            z.sicherheit.stelle(self.geduld_ms, move || l5.stimme_zu_ende("Sicherheitsnetz"));
        });
    }

    /// Nicht nur auf die Meldungen verlassen: selbst nachsehen, ob der Browser noch spricht.
    fn sieh_nach(self: &Rc<Self>, t0: f64, versuch: u32) {
        let Some(s) = synth().filter(|_| ist_aktuell(self.mein)) else { return };
        let lauf = Date::now() - t0;
        if self.gestartet.get() {
            if !s.speaking() && !s.pending() {
                self.stimme_zu_ende("nachgesehen");
            }
        } else if lauf > 1500.0 && versuch == 0 {
            // Hängt die Warteschlange (Satz startet nicht)? Zurücksetzen und noch einmal versuchen.
            protokoll("startet nicht – setze Sprachausgabe zurück", &self.kurz);
            Z.with(halte_beobachter);
            drop(Z.with(|z| z.satz.take()));
            s.cancel();
            Z.with(|z| z.letzter_abbruch.set(Date::now()));
            self.clone().sprich_nach(ABBRUCH_PAUSE_MS as u32, 1);
        } else if lauf > 2500.0 {
            self.stimme_zu_ende("nie gestartet");
        }
    }

    fn stimme_zu_ende(&self, grund: &str) {
        if !ist_aktuell(self.mein) || self.beendet.replace(true) {
            return;
        }
        protokoll(format!("Ende ({grund})"), &self.kurz);
        Z.with(|z| {
            halte_beobachter(z);
            z.sicherheit.halt();
        });
        drop(Z.with(|z| z.satz.take()));
        self.melde_ende();
    }
}

// ---------- Vorlesen und danach von allein weiter ----------

/// Gespräche laufen von allein weiter: Text (ggf. vorlesen) und `nach_ms` danach `fertig` aufrufen.
/// Wird wirklich gesprochen, geht es nach dem Satzende weiter; sonst nach der Lesezeit (Textlänge × 90 ms + 2 s).
/// Der Rückgabewert bricht das Warten ab, sobald er weggeworfen wird.
#[must_use]
pub fn sprich_und_warte(
    text: &str,
    figur: Sprecher,
    vorlesen: bool,
    nach_ms: u32,
    fertig: impl FnOnce() + 'static,
) -> Warten {
    let zeichen = text.chars().count() as u32;
    let lesezeit = f64::from(zeichen * 90 + 2000);
    let beginn = Date::now();
    let w = Rc::new(WartenInnen {
        timer: Wecker::default(),
        netz: Wecker::default(),
        erledigt: Cell::new(false),
        fertig: RefCell::new(Some(Box::new(fertig))),
    });
    let lies = move || setze_stand(move || (Date::now() - beginn) / lesezeit);
    if !vorlesen {
        stoppe();
        w.nach(lesezeit as u32);
        lies();
        return Warten(w);
    }
    // Sicherheitsnetz: z. B. wenn „Noch mal vorlesen“ diesen Satz ersetzt hat und sein Ende nie kommt
    let w1 = w.clone();
    w.netz.stelle(zeichen * 130 + 8000, move || w1.nach(nach_ms));
    let w2 = w.clone();
    let geht = sprich_mit(
        &[text],
        figur,
        Some(Box::new(move |echt| {
            if echt {
                w2.nach(nach_ms);
            } else {
                w2.nach((lesezeit - (Date::now() - beginn)).max(0.0) as u32);
                lies();
            }
        })),
    );
    if !geht {
        w.nach(lesezeit as u32);
        lies();
    }
    Warten(w)
}

struct WartenInnen {
    timer: Wecker,
    netz: Wecker,
    erledigt: Cell<bool>,
    fertig: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl WartenInnen {
    fn nach(self: &Rc<Self>, ms: u32) {
        if self.erledigt.replace(true) {
            return;
        }
        self.netz.halt();
        setze_stand(|| 1.0);
        let w = self.clone();
        self.timer.stelle(ms, move || {
            let f = w.fertig.take();
            if let Some(f) = f {
                f();
            }
        });
    }
}

pub struct Warten(Rc<WartenInnen>);

impl Drop for Warten {
    fn drop(&mut self) {
        self.0.erledigt.set(true);
        self.0.timer.halt();
        self.0.netz.halt();
        self.0.fertig.take();
    }
}
