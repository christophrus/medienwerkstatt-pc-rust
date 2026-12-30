//! Eine Lektion: links die Übungsfläche, rechts Ilona und Klaus mit Schritten, Hilfe und Rückwegen.

use std::cell::{Cell, RefCell};

use leptos::html::Div;
use leptos::prelude::*;
use pw_kern::abweg::{Abweg, abweg};
use pw_kern::bedingungen::erfuellt;
use pw_kern::lektionen::lektion as finde_lektion;
use pw_kern::profil::Profil;
use pw_kern::quests::{fuelle, quest_fuer};
use pw_kern::sprechtexte::{ECHTE_TASTATUR, GUT_GEMACHT, KNOPF_ERKLAERUNG};
use pw_kern::store::{self, mit};
use pw_kern::typen::{Buehne, Ereignis, EreignisTyp, Lektion, Quest, Satz, Sprecher};
use pw_kern::weg::{folge_vorhanden, knopf_noch_neu, quest_fertig, vorher_in_quest};
use web_sys::{Event, KeyboardEvent, MouseEvent};

use super::figur::Fernseher;
use super::hinweis::{Hinweis, knopf_hilfe};
use super::quest_szene::QuestSzene;
use super::sprache::{self, Warten, sprich, sprich_und_warte, spricht_gerade};
use super::warten::WarteText;
use super::zeiger;
use crate::buehnen::{BILDTASTATUR, Spiel};
use crate::desktop::Desktop;
use crate::helfer::{Geteilt, Wecker, frisch, geteilt, lausche_hier, trifft, wecker};
use crate::menue::{MenueKnopf, angehalten, menue_offen};
use crate::zustand::{markiere_erledigt, merke_letzte, waehle};

const IDLE_MS: u32 = 60_000;
const IDLE_OHNE_KLICK_MS: u32 = 45_000;
const GUT_MS: u32 = 1000;
const WEITER_MS: u32 = 3000;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Phase {
    Intro,
    Schritt,
    Erfolg,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Stand {
    /// zählt hoch, wenn die Aufgabe von vorn beginnt
    bau: u32,
    phase: Phase,
    intro: usize,
    schritt: usize,
    einwurf_gesehen: bool,
    /// Stelle in der Folge nach dem Erfolg (Erfolgstexte, ggf. Quest-Ende, Überleitung)
    erfolg: usize,
    /// Beim Erfolg: Schließt diese Lektion die Quest ab?
    quest_ende: bool,
    /// 0 = keine, 1 = Tipp, 2 = Rahmen, 3 = Hand
    hilfe: u8,
    gut: bool,
    idle: bool,
}

impl Stand {
    fn anfang(l: &Lektion, bau: u32) -> Self {
        Self {
            bau,
            phase: if l.intro.is_empty() { Phase::Schritt } else { Phase::Intro },
            intro: 0,
            schritt: 0,
            einwurf_gesehen: false,
            erfolg: 0,
            quest_ende: false,
            hilfe: 0,
            gut: false,
            idle: false,
        }
    }
}

/// Wie es weitergeht, von allein oder mit „Los geht’s“
#[derive(Clone, Copy, PartialEq)]
enum Tat {
    Intro(usize),
    Loslegen,
    EinwurfGesehen,
    Erfolg(usize),
    NaechsteLektion,
}

/// Was gerade gesagt wird und wie es weitergeht (ergibt sich aus dem Stand)
#[derive(Clone, PartialEq)]
struct Lage {
    figur: Sprecher,
    text: String,
    zeigt_einwurf: bool,
    /// Die Schluss-Szene der Station läuft
    szene: bool,
    letzter_posten: bool,
    weiter: Option<Tat>,
    /// „Los geht’s“ vor der Übung ist der einzige Knopf in einem Gespräch, alles andere läuft von allein weiter.
    los_knopf: bool,
    /// Geht von allein weiter, so viele ms nach dem Vorlesen
    auto: Option<(Tat, u32)>,
}

enum Posten {
    Satz(Satz),
    Szene,
}

thread_local! {
    /// Nummer der Lektion, die gerade läuft. Eine alte darf auf Ereignisse der neuen nicht mehr reagieren.
    static LAEUFT: Cell<u32> = const { Cell::new(0) };
}

/// Ablauf einer Lektion, unabhängig davon, wie sie gezeichnet wird
struct Ablauf {
    nr: u32,
    lektion: Lektion,
    quest: Option<&'static Quest>,
    naechste: Option<&'static str>,
    /// Ende der letzten Aufgabe ohne Klicken: Hier muss zum ersten Mal unten rechts geklickt werden.
    knopf_neu: bool,
    profil: Memo<Profil>,
    stand: ArcRwSignal<Stand>,
    stumm: Cell<bool>,
    war_fertig: Cell<bool>,
    /// Speicher-Ereignisse aus der kurzen „Gut gemacht!“-Pause; sie zählen schon für den nächsten Schritt.
    nachhol: RefCell<Vec<Ereignis>>,
    /// Höchster Zählerstand der Übung. Wer schneller ist als die Anleitung, muss nichts doppelt machen.
    zaehler: Cell<u32>,
    /// Jemand hat die gezeichnete Tastatur angeklickt. Gilt, bis eine echte Taste gedrückt wird.
    bild_geklickt: ArcRwSignal<bool>,
    gut_timer: Geteilt<Wecker>,
    idle_timer: Geteilt<Wecker>,
}

/// Die Überleitung einer Aufgabe („Schau mal, da hängen Bilder …“) wird erst am Anfang der nächsten Aufgabe
/// derselben Quest gesprochen – dann sieht man schon, wovon die Rede ist.
fn mit_ueberleitung(l: &Lektion) -> Lektion {
    let mut l = l.clone();
    if let Some(u) = vorher_in_quest(&l.id).and_then(finde_lektion).and_then(|v| v.ueberleitung.clone()) {
        l.intro.insert(0, u);
    }
    l
}

impl Ablauf {
    fn neu(roh: &'static Lektion, profil: Memo<Profil>) -> Geteilt<Self> {
        let lektion = mit_ueberleitung(roh);
        let quest = quest_fuer(&lektion.id);
        let naechste = folge_vorhanden(&lektion.id);
        let knopf_neu = lektion.ohne_klick
            && naechste.and_then(finde_lektion).is_some_and(|n| !n.ohne_klick)
            && profil.with_untracked(|p| knopf_noch_neu(&p.erledigt));
        let nr = LAEUFT.with(|l| {
            l.set(l.get() + 1);
            l.get()
        });
        geteilt(Self {
            nr,
            quest,
            naechste,
            knopf_neu,
            profil,
            stand: ArcRwSignal::new(Stand::anfang(&lektion, 0)),
            stumm: Cell::new(false),
            war_fertig: Cell::new(quest.is_none_or(|q| profil.with_untracked(|p| quest_fertig(q, &p.erledigt)))),
            nachhol: RefCell::default(),
            zaehler: Cell::new(0),
            bild_geklickt: ArcRwSignal::new(false),
            gut_timer: wecker(),
            idle_timer: wecker(),
            lektion,
        })
    }

    fn jetzt(&self) -> Stand {
        self.stand.get_untracked()
    }

    fn aendere(&self, f: impl FnOnce(&mut Stand)) {
        let mut neu = self.jetzt();
        f(&mut neu);
        if neu != self.jetzt() {
            self.stand.set(neu);
        }
    }

    fn vorlesen(&self) -> bool {
        self.lektion.ohne_klick || self.profil.with_untracked(|p| p.sprache)
    }

    fn fuelle(&self, text: &str) -> String {
        self.profil.with_untracked(|p| fuelle(text, &p.name))
    }

    fn sprich_tipp(&self) {
        if let Some(sch) = self.lektion.schritte.get(self.jetzt().schritt).filter(|_| self.vorlesen()) {
            sprich(&[&self.fuelle(&sch.tipp)], Sprecher::Ilona);
        }
    }
}

/// Wer eine Weile nichts tut, bekommt Hilfe angeboten.
fn idle_neu(a: &Geteilt<Ablauf>) {
    a.idle_timer.halt();
    a.aendere(|s| s.idle = false);
    let ohne_klick = a.lektion.ohne_klick;
    let b = a.clone();
    a.idle_timer.stelle(if ohne_klick { IDLE_OHNE_KLICK_MS } else { IDLE_MS }, move || {
        let s = b.jetzt();
        if s.phase != Phase::Schritt {
        } else if menue_offen() {
            idle_neu(&b);
        } else if !ohne_klick {
            b.aendere(|s| s.idle = true);
        } else if s.hilfe == 0 {
            // Wer noch nicht klicken kann: von selbst die erste Hilfe zeigen
            b.aendere(|s| s.hilfe = 1);
            b.sprich_tipp();
        }
    });
}

fn erfolgreich(a: &Ablauf) {
    if a.jetzt().phase == Phase::Erfolg {
        return;
    }
    a.gut_timer.halt();
    a.idle_timer.halt();
    let (id, mut erledigt) = a.profil.with_untracked(|p| (p.id.clone(), p.erledigt.clone()));
    erledigt.push(a.lektion.id.clone());
    let fertig = a.quest.is_some_and(|q| quest_fertig(q, &erledigt));
    let ende = fertig && !a.war_fertig.replace(a.war_fertig.get() || fertig);
    a.aendere(|s| {
        *s = Stand { phase: Phase::Erfolg, erfolg: 0, gut: false, idle: false, hilfe: 0, quest_ende: ende, ..*s }
    });
    markiere_erledigt(&id, &a.lektion.id);
}

fn weiter_schritt(a: &Geteilt<Ablauf>) {
    let vorher = a.jetzt();
    if vorher.gut {
        return;
    }
    a.aendere(|s| s.gut = true);
    let a2 = a.clone();
    a.gut_timer.stelle(GUT_MS, move || {
        let a = &a2;
        let schritt = vorher.schritt + 1;
        if schritt >= a.lektion.schritte.len() {
            return erfolgreich(a);
        }
        a.aendere(|s| *s = Stand { schritt, hilfe: 0, einwurf_gesehen: false, gut: false, idle: false, ..*s });
        idle_neu(a);
        pruefe(a, None); // Zustandsbedingung des neuen Schritts evtl. schon erfüllt
        for ev in a.nachhol.take() {
            pruefe(a, Some(&ev));
        }
        if a.zaehler.get() > 0 {
            pruefe(a, Some(&Ereignis::fortschritt(a.zaehler.get() as usize)));
        }
    });
}

/// Nach jedem Ereignis und jeder Änderung: Ist der Schritt oder die ganze Aufgabe geschafft?
fn pruefe(a: &Geteilt<Ablauf>, ev: Option<&Ereignis>) {
    let s = a.jetzt();
    if s.phase != Phase::Schritt || a.stumm.get() || LAEUFT.get() != a.nr {
        return;
    }
    idle_neu(a);
    let schon_geklickt = a.bild_geklickt.get_untracked();
    match ev {
        Some(e) if e.typ == EreignisTyp::Geklickt && e.name.as_deref() == Some(BILDTASTATUR) && !s.gut => {
            // Beim ersten Mal wird der Abweg vorgelesen, bei weiteren Klicks wird wiederholt.
            if !schon_geklickt {
                a.bild_geklickt.set(true);
            } else if a.vorlesen() && !untrack(spricht_gerade) {
                sprich(&[ECHTE_TASTATUR], Sprecher::Ilona);
            }
        }
        Some(e) if e.typ == EreignisTyp::Taste && schon_geklickt => {
            sprache::stoppe();
            a.bild_geklickt.set(false);
        }
        _ => {}
    }
    if let Some(Ereignis { typ: EreignisTyp::SpielFortschritt, wert: Some(w), .. }) = ev {
        a.zaehler.set(a.zaehler.get().max(*w));
    }
    if a.lektion.ziel.as_ref().is_some_and(|z| mit(|st| erfuellt(z, st, ev))) {
        return erfolgreich(a);
    }
    if s.gut {
        if let Some(ev) = ev
            && matches!(ev.typ, EreignisTyp::Gespeichert | EreignisTyp::RueckfrageGeoeffnet)
        {
            a.nachhol.borrow_mut().push(ev.clone());
        }
        return;
    }
    if a.lektion.schritte.get(s.schritt).is_some_and(|sch| mit(|st| erfuellt(&sch.bis, st, ev))) {
        weiter_schritt(a);
    }
}

impl Ablauf {
    fn aufbauen(&self) {
        self.stumm.set(true);
        self.nachhol.take();
        self.zaehler.set(0);
        self.bild_geklickt.set(false);
        store::load_lesson(&self.lektion.start);
        store::set_doppelklick_ms(self.profil.with_untracked(|p| p.doppelklick_ms));
        self.stumm.set(false);
    }

    // ---------- Folge nach dem Erfolg ----------

    fn posten(&self, quest_ende: bool) -> Vec<Posten> {
        let l = &self.lektion;
        let gleiche_quest = self.naechste.and_then(quest_fuer).zip(self.quest).is_some_and(|(a, b)| a.id == b.id);
        let mut p: Vec<_> = l.erfolg.iter().cloned().map(Posten::Satz).collect();
        if quest_ende {
            p.push(Posten::Szene);
        }
        // Innerhalb der Quest kommt die Überleitung erst in der nächsten Aufgabe (siehe mit_ueberleitung).
        if let Some(u) = l.ueberleitung.as_ref().filter(|_| !gleiche_quest) {
            p.push(Posten::Satz(u.clone()));
        }
        if self.knopf_neu {
            p.push(Posten::Satz(Satz { sprecher: Sprecher::Ilona, text: KNOPF_ERKLAERUNG.into() }));
        }
        if matches!(p.last(), None | Some(Posten::Szene)) {
            let text = if self.naechste.is_some() {
                "Wie geht es weiter? Wir können gleich weitermachen, oder du machst erst eine Pause."
            } else {
                "Das war die letzte Aufgabe auf dem Weg. Du kannst alles noch mal üben oder eine Pause machen."
            };
            p.push(Posten::Satz(Satz { sprecher: Sprecher::Ilona, text: text.into() }));
        }
        p
    }

    /// Geht es nach dieser Aufgabe von allein mit der nächsten weiter?
    fn kette(&self, s: &Stand) -> bool {
        let naechste = self.naechste.and_then(finde_lektion);
        self.lektion.ohne_klick && naechste.is_some_and(|n| n.ohne_klick) && !s.quest_ende
    }

    fn lage(&self, s: &Stand) -> Lage {
        let l = &self.lektion;
        let mut lage = Lage {
            figur: Sprecher::Ilona,
            text: String::new(),
            zeigt_einwurf: false,
            szene: false,
            letzter_posten: false,
            weiter: None,
            los_knopf: false,
            auto: None,
        };
        let sagt = |lage: &mut Lage, sprecher: Sprecher, text: &str| {
            lage.figur = sprecher;
            lage.text = self.fuelle(text);
        };
        match s.phase {
            Phase::Intro => {
                let i = &l.intro[s.intro];
                sagt(&mut lage, i.sprecher, &i.text);
                lage.los_knopf = s.intro + 1 >= l.intro.len();
                lage.weiter = Some(if lage.los_knopf { Tat::Loslegen } else { Tat::Intro(s.intro + 1) });
            }
            Phase::Schritt => {
                let sch = &l.schritte[s.schritt];
                if let Some(e) = sch.einwurf.as_ref().filter(|_| !s.einwurf_gesehen && !s.gut) {
                    lage.zeigt_einwurf = true;
                    sagt(&mut lage, e.sprecher, &e.text);
                    lage.weiter = Some(Tat::EinwurfGesehen);
                } else {
                    sagt(&mut lage, sch.sprecher, if s.gut { GUT_GEMACHT } else { &sch.text });
                }
            }
            Phase::Erfolg => {
                let posten = self.posten(s.quest_ende);
                let i = s.erfolg.min(posten.len() - 1);
                match &posten[i] {
                    Posten::Satz(x) => sagt(&mut lage, x.sprecher, &x.text),
                    Posten::Szene => lage.szene = true,
                }
                lage.letzter_posten = i + 1 == posten.len();
                if !lage.letzter_posten {
                    lage.weiter = Some(Tat::Erfolg(i + 1));
                }
            }
        }
        if !lage.szene {
            lage.auto = match lage.weiter {
                // Nur vor der Übung wartet „Los geht’s“ (außer bei Lektionen ohne Klick).
                Some(tat) => (l.ohne_klick || !lage.los_knopf).then_some((tat, 1500)),
                None if lage.letzter_posten && self.kette(s) => Some((Tat::NaechsteLektion, WEITER_MS)),
                None => None,
            };
        }
        lage
    }
}

/// Grundsatz: Ein gefüllter, pulsierender Knopf heißt „hier klicken“. Soll die Person selbst etwas tun, gibt es
/// keinen solchen Knopf – dafür „Du bist dran!“ und einen Rahmen um die Übungsfläche.
#[derive(Clone, Copy, PartialEq)]
enum Modus {
    Nichts,
    Knopf,
    Dran,
    Gleich,
    Hoeren,
    Wahl,
}

/// Ändert sich etwas davon, wird (neu) vorgelesen.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Anlass {
    stand: Stand,
    wieder: u32,
    laut: bool,
    szene: bool,
    angehalten: bool,
}

/// Was auf der gesperrten Übungsfläche steht
#[derive(Clone, PartialEq, Eq, Hash)]
struct Sperrtext {
    /// Mit Balken, erste Zeile fett: Es wird gerade gesprochen oder gelesen.
    wartet: bool,
    oben: String,
    unten: &'static str,
}

/// Klicks neben die Übung lassen den Cursor, wo er ist: Sonst ginge z. B. das Namensfeld beim Umbenennen zu.
fn fokus_lassen(e: MouseEvent) {
    e.prevent_default();
}

#[component]
pub fn LektionAnsicht(
    profil: Memo<Profil>,
    lektion: &'static Lektion,
    on_uebersicht: Callback<()>,
    /// Direkt weiter zu einer anderen Aufgabe (ohne Umweg über die Übersicht)
    on_lektion: Callback<String>,
) -> impl IntoView {
    profil.with_untracked(|p| sprache::setze_name(&p.name));
    let a = Ablauf::neu(lektion, profil);
    a.aufbauen();
    merke_letzte(&profil.with_untracked(|p| p.id.clone()), &lektion.id);
    if a.jetzt().phase == Phase::Schritt {
        idle_neu(&a);
    }
    let (a1, a2) = (a.clone(), a.clone());
    let hoerer = [
        store::on_event(move |ev| pruefe(&a1, Some(ev))),
        store::beobachte(move || pruefe(&a2, None)),
    ];
    on_cleanup(move || hoerer.into_iter().for_each(store::abmelden));

    // ---------- Abgeleitetes ----------
    let ohne_klick = lektion.ohne_klick;
    let n_schritte = lektion.schritte.len();
    let stand = a.stand.clone();
    let stand = Memo::new(move |_| stand.get());
    let a1 = a.clone();
    let lage = Memo::new(move |_| a1.lage(&stand.get()));
    let vorlesen = Memo::new(move |_| ohne_klick || profil.with(|p| p.sprache));
    let phase = Memo::new(move |_| stand.get().phase);
    let zeigt_einwurf = Memo::new(move |_| lage.with(|l| l.zeigt_einwurf));
    let hilfe = Memo::new(move |_| stand.get().hilfe);
    let gut = Memo::new(move |_| stand.get().gut);
    let szene = Memo::new(move |_| lage.with(|l| l.szene));
    let letzter_posten = Memo::new(move |_| lage.with(|l| l.letzter_posten));
    // Der Schritt, an dem gerade gearbeitet wird
    let am_schritt = Memo::new(move |_| (phase.get() == Phase::Schritt && !gut.get()).then(|| stand.get().schritt));

    // Aus Versehen woanders gelandet? Dann führt die Begleitung sofort zurück: Hinweistext, Rahmen und zeigende Hand.
    let a1 = a.clone();
    let abweg = waehle(move |st| abweg(&a1.lektion, am_schritt.get()?, st));
    // Oder die gezeichnete Tastatur angeklickt?
    let bild_geklickt = a.bild_geklickt.clone();
    let bild_abweg = Memo::new(move |_| bild_geklickt.get() && am_schritt.get().is_some());
    let abweg: Memo<Option<Abweg>> = Memo::new(move |_| match (zeigt_einwurf.get(), bild_abweg.get()) {
        (true, _) => None,
        (_, true) => Some(Abweg { text: ECHTE_TASTATUR.into(), ziele: vec![], vorrang: true }),
        _ => abweg.get(),
    });

    // Beim Tastatur-Hinweis darf man sofort tippen.
    let zuhoeren = Memo::new(move |_| {
        spricht_gerade() && am_schritt.get().is_some() && !zeigt_einwurf.get() && !bild_abweg.get()
    });
    // Solange Ilona oder Klaus sprechen, bleibt die Übungsfläche zu – erst zuhören, dann handeln.
    let gesperrt = Memo::new(move |_| phase.get() != Phase::Schritt || zeigt_einwurf.get() || zuhoeren.get());
    let modus = Memo::new(move |_| {
        lage.with(|l| match phase.get() {
            _ if l.szene => Modus::Nichts,
            Phase::Schritt if !l.zeigt_einwurf => match (gut.get(), zuhoeren.get()) {
                (true, _) => Modus::Nichts,
                (_, true) => Modus::Gleich,
                _ => Modus::Dran,
            },
            _ if l.auto.is_some() => Modus::Hoeren,
            _ if l.weiter.is_some() => Modus::Knopf,
            _ => Modus::Wahl,
        })
    });

    // ---------- Weiter ----------
    let a1 = a.clone();
    let tue = move |tat: Tat| match tat {
        Tat::Intro(i) => a1.aendere(|s| s.intro = i),
        Tat::Loslegen => {
            a1.aendere(|s| *s = Stand { phase: Phase::Schritt, hilfe: 0, ..*s });
            idle_neu(&a1);
        }
        Tat::EinwurfGesehen => {
            a1.aendere(|s| s.einwurf_gesehen = true);
            idle_neu(&a1);
        }
        Tat::Erfolg(i) => a1.aendere(|s| s.erfolg = i),
        Tat::NaechsteLektion => {
            if let Some(id) = a1.naechste {
                on_lektion.run(id.into());
            }
        }
    };
    let tue = StoredValue::new_local(tue);
    let weiter = move |_: MouseEvent| {
        if let Some(tat) = lage.with_untracked(|l| l.weiter) {
            tue.with_value(|f| f(tat));
        }
    };
    let a1 = a.clone();
    let von_vorn = move |_: MouseEvent| {
        a1.gut_timer.halt();
        a1.idle_timer.halt();
        a1.aufbauen();
        let neu = Stand::anfang(&a1.lektion, a1.jetzt().bau + 1);
        a1.stand.set(neu);
        if neu.phase == Phase::Schritt {
            idle_neu(&a1);
        }
    };

    // ---------- Vorlesen bei jedem Wechsel des Textes (und ggf. automatisch weiter) ----------
    // Zählt „Noch mal vorlesen“, während es von allein weiterginge: Dann beginnt auch das Warten neu.
    let wieder = RwSignal::new(0u32);
    let anlass = Memo::new(move |_| {
        let s = Stand { hilfe: 0, idle: false, quest_ende: false, ..stand.get() };
        Anlass { stand: s, wieder: wieder.get(), laut: vorlesen.get(), szene: szene.get(), angehalten: angehalten() }
    });
    let abweg_text = Memo::new(move |_| abweg.with(|a| a.as_ref().map(|a| a.text.clone()).unwrap_or_default()));
    let warten = geteilt(RefCell::new(None::<Warten>));
    let warten1 = warten.clone();
    Effect::new(move |alt: Option<(Anlass, String)>| {
        let (anlass, abweg) = (anlass.get(), abweg_text.get());
        let Anlass { laut, szene, angehalten, .. } = anlass;
        let (alter_anlass, alter_abweg) = alt.unzip();
        if alter_anlass != Some(anlass) {
            drop(warten1.replace(None));
            let l = lage.get_untracked();
            if szene {
                // Die Szene spricht selbst.
            } else if angehalten {
                sprache::stoppe();
            } else if let (false, Some((tat, ms))) = (l.text.is_empty(), l.auto) {
                let fertig = move || {
                    tue.try_with_value(|f| f(tat));
                };
                warten1.replace(Some(sprich_und_warte(&l.text, l.figur, laut, ms, fertig)));
            } else if laut && !l.text.is_empty() {
                sprich(&[&l.text], l.figur);
            } else {
                sprache::stoppe();
            }
        }
        if laut && !abweg.is_empty() && alter_abweg.as_ref() != Some(&abweg) {
            sprich(&[&abweg], Sprecher::Ilona);
        }
        (anlass, abweg)
    });
    on_cleanup(move || {
        drop(warten.replace(None));
        sprache::stoppe();
    });

    // Gesperrt heißt auch: Tasten erreichen die Übungsfläche nicht (nur die Knöpfe rechts).
    for name in ["keydown", "keyup"] {
        lausche_hier(&window(), name, true, move |e: KeyboardEvent| {
            let e_ref: &Event = &e;
            if !gesperrt.get_untracked() || trifft(e_ref, ".pw-panel, .pw-szene-overlay") {
                return;
            }
            e.stop_immediate_propagation();
            // Das Menü lässt sich trotzdem jederzeit öffnen.
            if e.key() != "Escape" {
                e.prevent_default();
            }
        });
    }

    // ---------- Übungsfläche ----------
    let spiel = match lektion.buehne {
        Some(Buehne::Spiel { spiel }) => Some(spiel),
        _ => None,
    };
    let flaeche = move |_| match spiel {
        Some(spiel) => view! { <Spiel spiel=spiel name=profil.with_untracked(|p| p.name.clone()) /> }.into_any(),
        None => view! { <Desktop /> }.into_any(),
    };
    let sperrtext = Memo::new(move |_| {
        let (modus, spricht) = (modus.get(), spricht_gerade());
        let wer = || {
            let f = if abweg_text.with(String::is_empty) { lage.with(|l| l.figur) } else { Sprecher::Ilona };
            format!("{} spricht.", f.name())
        };
        let (wartet, oben, unten) = match modus {
            Modus::Knopf if spricht => (true, wer(), "Danach klick auf „Los geht’s“. ▶"),
            Modus::Wahl if spricht => (true, wer(), "Danach geht es rechts weiter. ▶"),
            Modus::Knopf => (false, "Hier geht es gleich weiter.".into(), "Klick erst rechts auf „Los geht’s“. ▶"),
            Modus::Wahl => (false, "Rechts kannst du wählen, wie es weitergeht. ▶".into(), ""),
            Modus::Hoeren | Modus::Gleich if !vorlesen.get() => {
                (true, "Lies in Ruhe.".into(), "Gleich geht es weiter.")
            }
            Modus::Gleich => (true, wer(), "Gleich bist du dran."),
            Modus::Hoeren => (true, wer(), "Gleich geht es weiter."),
            Modus::Nichts | Modus::Dran => return None,
        };
        Some(Sperrtext { wartet, oben, unten })
    });
    let zeige_sperrtext = |t: Option<Sperrtext>| {
        let Sperrtext { wartet, oben, unten } = t?;
        let umbruch = (!unten.is_empty()).then(|| view! { <br /> });
        Some(if wartet {
            view! { <WarteText><b>{oben}</b>{umbruch}{unten}</WarteText> }.into_any()
        } else {
            view! { <div class="pw-lock-text">{oben}{umbruch}{unten}</div> }.into_any()
        })
    };
    let sperre = move || {
        gesperrt.get().then(|| {
            // Nach der Übung bleibt das Ergebnis farbig, damit man sich daran freuen kann.
            let klasse = move || {
                let grau = if phase.get() == Phase::Erfolg { "" } else { " pw-lock-grau" };
                let wartet = matches!(modus.get(), Modus::Hoeren | Modus::Gleich);
                format!("pw-lock{grau}{}", if wartet { " pw-lock-wartet" } else { "" })
            };
            view! {
                <div class=klasse on:mousedown=fokus_lassen>
                    {frisch(
                        // Bei jedem neuen Text beginnt der Balken von vorn.
                        move || (sperrtext.get(), anlass.get(), abweg_text.get()),
                        move |(t, _, _)| zeige_sperrtext(t),
                    )}
                </div>
            }
        })
    };

    // ---------- Freigabe ----------
    let flaeche_ref = NodeRef::<Div>::new();
    let jetzt_du = RwSignal::new(false);
    let war_gesperrt = geteilt(Cell::new(false));
    let (zeig, hol, weg) = (wecker(), wecker(), wecker());
    let freigabe = Memo::new(move |_| (gesperrt.get(), modus.get() == Modus::Dran, stand.get().schritt));
    Effect::new(move |_| {
        let (gesperrt, bereit, _) = freigabe.get();
        [&zeig, &hol, &weg].iter().for_each(|w| w.halt());
        if gesperrt {
            war_gesperrt.set(true);
        }
        zeiger::halte_zurueck(bereit);
        if !bereit {
            return jetzt_du.set(false);
        }
        // Kurz warten: Am Anfang eines Schritts beginnt das Vorlesen erst einen Augenblick später und sperrt dann wieder.
        let war = war_gesperrt.clone();
        zeig.stelle(80, move || {
            if war.replace(false) {
                jetzt_du.set(true);
            }
        });
        // Liegt die Maus schon auf dem Richtigen, zählt das nach einem kurzen Moment.
        hol.stelle(600, move || {
            if let Some(f) = flaeche_ref.get_untracked() {
                zeiger::nachholen(&f);
            }
        });
        weg.stelle(1900, move || jetzt_du.set(false));
    });
    on_cleanup(|| zeiger::halte_zurueck(false));

    // ---------- Rechte Seite ----------
    let namensfeld_offen = waehle(|s| s.renaming_id.is_some());
    let wer_ist_dran = move || {
        let hoeren = |text: &'static str| {
            view! { <div class="pw-dran pw-dran-hoeren" role="status">{text}</div> }.into_any()
        };
        match modus.get() {
            Modus::Dran => {
                let tastatur = move || spiel.is_some_and(|s| s.mit_tastatur()) || namensfeld_offen.get();
                view! {
                    <div class="pw-dran pw-dran-du" role="status">
                        <span class="pw-dran-gross">"Du bist dran!"</span>
                        <span class="pw-dran-klein">
                            // Kein „Links“ bei der Tastatur: Sonst klicken manche auf die gezeichneten Tasten.
                            {move || {
                                if tastatur() {
                                    "Tipp auf deiner Tastatur ⌨️".into_any()
                                } else {
                                    view! {
                                        <span aria-hidden="true">"◀ "</span>
                                        "Links, mit der Maus 🖱️"
                                    }
                                        .into_any()
                                }
                            }}
                        </span>
                    </div>
                }
                .into_any()
            }
            Modus::Knopf => view! {
                <div class="pw-dran pw-dran-knopf" role="status">
                    {move || match (spricht_gerade(), vorlesen.get()) {
                        (true, _) => "Hör erst zu. Dann klick",
                        (_, true) => "Klick jetzt",
                        _ => "Lies in Ruhe. Dann klick",
                    }}
                    " unten auf "
                    <b>"„Los geht’s“"</b>
                    "."
                    <span aria-hidden="true" class="pw-dran-pfeil">"▼"</span>
                </div>
            }
            .into_any(),
            Modus::Gleich => hoeren("Hör erst zu. Gleich bist du dran."),
            Modus::Hoeren if vorlesen.get() => hoeren("Hör zu. Es geht von allein weiter."),
            Modus::Hoeren => hoeren("Lies in Ruhe. Es geht von allein weiter."),
            Modus::Nichts | Modus::Wahl => ().into_any(),
        }
    };
    let abweg_oder_dran = move || {
        let t = abweg_text.get();
        if t.is_empty() {
            return wer_ist_dran().into_any();
        }
        let t = t.strip_prefix("Hoppla, ").unwrap_or(&t);
        let mut z = t.chars();
        let gross: String = z.next().into_iter().flat_map(char::to_uppercase).chain(z).collect();
        view! {
            <div class="pw-abweg" role="status">
                <b>"Hoppla!"</b>
                {gross}
            </div>
        }
        .into_any()
    };
    let a1 = a.clone();
    let tipp = Memo::new(move |_| a1.fuelle(a1.lektion.schritte.get(stand.get().schritt).map_or("", |s| &s.tipp)));
    let zeigt_tipp = Memo::new(move |_| phase.get() == Phase::Schritt && !zeigt_einwurf.get() && hilfe.get() >= 1);
    let angebot = move || {
        (stand.get().idle && am_schritt.get().is_some() && hilfe.get() == 0 && !zeigt_einwurf.get()).then(|| {
            view! {
                <div class="pw-offer">"Möchtest du einen Tipp? Du kannst unten auf den Knopf klicken."</div>
            }
        })
    };
    let fortschritt = move || match phase.get() {
        Phase::Schritt => format!("Schritt {} von {n_schritte}", stand.get().schritt + 1),
        Phase::Erfolg => format!("Alle {n_schritte} Schritte geschafft"),
        Phase::Intro => "Gleich geht es los".into(),
    };
    let punkt = move |i: usize| {
        move || {
            let s = stand.get();
            let hier = s.phase == Phase::Schritt && i == s.schritt;
            match s.phase {
                Phase::Erfolg => "pw-dot pw-past",
                Phase::Schritt if i < s.schritt || (hier && s.gut) => "pw-dot pw-past",
                _ if hier => "pw-dot pw-now",
                _ => "pw-dot",
            }
        }
    };
    let a1 = a.clone();
    let hilfe_knopf = move || {
        am_schritt.get().filter(|_| !zeigt_einwurf.get())?;
        let name = *["Ich brauche einen Tipp", "Zeig mir, wo", "Zeig es mir genau"].get(usize::from(hilfe.get()))?;
        let a = a1.clone();
        let mehr = move |_| {
            a.aendere(|s| *s = Stand { hilfe: s.hilfe + 1, idle: false, ..*s });
            idle_neu(&a);
            if a.jetzt().hilfe == 1 {
                a.sprich_tipp();
            }
        };
        Some(view! { <button class="pw-btn pw-sec" on:click=mehr>{name}</button> })
    };
    // Geht es von allein weiter, gibt es keinen Weiter-Knopf – er würde nur zum Klicken verleiten.
    let hat_weiter = Memo::new(move |_| lage.with(|l| l.los_knopf && l.auto.is_none()));
    let geht_allein = Memo::new(move |_| lage.with(|l| l.auto.is_some()));
    let naechste = a.naechste;
    let knopf_neu = a.knopf_neu;
    let naechste_knopf =
        Memo::new(move |_| naechste.is_some() && letzter_posten.get() && !szene.get() && !geht_allein.get());
    // Erster Knopf überhaupt: nach der Erklärung sofort groß, mit Goldrand und zeigender Hand
    let zeige_knopf = Memo::new(move |_| knopf_neu && naechste_knopf.get() && !spricht_gerade());
    // Später hilft die Hand erst, wenn jemand den Knopf eine Weile nicht findet.
    let sucht_knopf =
        Memo::new(move |_| !angehalten() && !zeige_knopf.get() && (hat_weiter.get() || naechste_knopf.get()));
    let gesagt = Memo::new(move |_| lage.with(|l| l.text.clone()));
    let hilfe_zum_knopf = knopf_hilfe(sucht_knopf, gesagt, vorlesen);
    let hand_am_knopf = Memo::new(move |_| (zeige_knopf.get() || hilfe_zum_knopf.get()) && !angehalten());
    let weiter_knopf = move || {
        hat_weiter.get().then(|| {
            let klasse = move || {
                if hilfe_zum_knopf.get() { "pw-btn pw-weiter pw-knopf-hilfe" } else { "pw-btn pw-weiter pw-ruft" }
            };
            view! {
                <button data-tutor="knopf:los" class=klasse on:click=weiter>
                    "Los geht’s "
                    <span aria-hidden="true">"▶"</span>
                </button>
            }
        })
    };
    let von_vorn = StoredValue::new_local(von_vorn);
    let nochmal = move |name: &'static str| {
        view! {
            <button class="pw-btn pw-sec pw-klein" on:click=move |e| von_vorn.with_value(|f| f(e))>
                {name}
            </button>
        }
    };
    let schluss = move || {
        letzter_posten.get().then(|| {
            view! {
                <div class="pw-paar">
                    {naechste
                        .filter(|_| !geht_allein.get())
                        .map(|id| {
                            view! {
                                <button
                                    data-tutor="knopf:naechste"
                                    class=move || {
                                        if zeige_knopf.get() {
                                            "pw-btn pw-knopf-neu"
                                        } else if hilfe_zum_knopf.get() {
                                            "pw-btn pw-knopf-hilfe"
                                        } else {
                                            "pw-btn pw-ruft"
                                        }
                                    }
                                    on:click=move |_| on_lektion.run(id.into())
                                >
                                    "Weiter zur nächsten Aufgabe"
                                </button>
                            }
                        })}
                    <button
                        class=if naechste.is_some() { "pw-btn pw-pause" } else { "pw-btn" }
                        on:click=move |_| on_uebersicht.run(())
                    >
                        "Pause"
                    </button>
                </div>
                {nochmal("Noch mal üben")}
            }
        })
    };
    let hat_text = Memo::new(move |_| vorlesen.get() && lage.with(|l| !l.text.is_empty()));
    let lies_vor = move |_| {
        if geht_allein.get_untracked() {
            return wieder.update(|n| *n += 1);
        }
        let l = lage.get_untracked();
        let tipp = if zeigt_tipp.get_untracked() { tipp.get_untracked() } else { String::new() };
        sprich(&[&l.text, &tipp], l.figur);
    };

    // ---------- Rahmen und Hand ----------
    // Der Abweg hat Vorrang vor der Hilfe zum Schritt.
    let zeige_auf = Memo::new(move |_| {
        if let Some(a) = abweg.get() {
            return Some((usize::MAX, a.ziele));
        }
        let nr = am_schritt.get().filter(|_| !zeigt_einwurf.get() && hilfe.get() >= 2)?;
        Some((nr, lektion.schritte[nr].ziel.clone()?))
    });
    let hand = Signal::derive(move || hilfe.get() >= 3 || !abweg_text.with(String::is_empty));

    let a1 = a.clone();
    let rechts_geklickt = move |_| {
        if a1.jetzt().phase == Phase::Schritt && LAEUFT.get() == a1.nr {
            idle_neu(&a1);
        }
    };
    let a1 = a.clone();
    let quest = a.quest;

    view! {
        <div class="pw-lektion">
            <div
                node_ref=flaeche_ref
                class=move || if modus.get() == Modus::Dran { "pw-desk pw-desk-dran" } else { "pw-desk" }
            >
                {frisch(move || stand.get().bau, flaeche)} {sperre}
                {move || jetzt_du.get().then(|| view! { <div class="pw-jetzt" aria-hidden="true">"Jetzt du!"</div> })}
            </div>

            <aside class="pw-panel" on:mousedown=fokus_lassen on:click=rechts_geklickt>
                <div class="pw-who-fig">
                    <Fernseher figur=Signal::derive(move || lage.with(|l| l.figur)) breite=150 />
                </div>

                <div class="pw-bubble" aria-live="polite">
                    {move || lage.with(|l| l.text.clone())}
                    {angebot}
                </div>

                {abweg_oder_dran}

                {move || {
                    zeigt_tipp
                        .get()
                        .then(|| {
                            view! {
                                <div class="pw-tipp">
                                    <b>"Tipp"</b>
                                    {move || tipp.get()}
                                </div>
                            }
                        })
                }}

                {move || (phase.get() == Phase::Erfolg).then(|| view! { <div class="pw-stamp">"Geschafft!"</div> })}

                {move || {
                    (letzter_posten.get() && geht_allein.get())
                        .then(|| {
                            view! { <div class="pw-gleich" role="status">"Gleich geht es weiter …"</div> }
                        })
                }}

                <div class="pw-prog">
                    {fortschritt}
                    <div class="pw-dots" aria-hidden="true">
                        {(0..n_schritte).map(|i| view! { <span class=punkt(i) /> }).collect_view()}
                    </div>
                </div>

                <div class="pw-spacer" />

                <div class="pw-actions">
                    {weiter_knopf} {hilfe_knopf}
                    {move || {
                        (phase.get() == Phase::Schritt && hilfe.get() == 3)
                            .then(|| view! { <div class="pw-help-done">"Nimm dir Zeit. Du schaffst das."</div> })
                    }} {schluss}
                    {move || {
                        hat_text
                            .get()
                            .then(|| {
                                view! {
                                    <button class="pw-btn pw-sec pw-klein" on:click=lies_vor>
                                        "Noch mal vorlesen"
                                    </button>
                                }
                            })
                    }} {move || (phase.get() != Phase::Erfolg).then(|| nochmal("Von vorn anfangen"))}
                    {move || {
                        (!letzter_posten.get())
                            .then(|| {
                                view! {
                                    <button
                                        class="pw-btn pw-sec pw-klein"
                                        on:click=move |_| on_uebersicht.run(())
                                    >
                                        "Pause / zur Übersicht"
                                    </button>
                                }
                            })
                    }} <MenueKnopf klasse="pw-btn pw-sec pw-klein" />
                </div>
            </aside>

            {frisch(
                move || zeige_auf.get(),
                move |z| z.map(|(_, ziele)| view! { <Hinweis ziele=ziele hand=hand /> }),
            )}

            {move || {
                hand_am_knopf
                    .get()
                    .then(|| {
                        let ziele = ["knopf:los", "knopf:naechste"].map(String::from).to_vec();
                        view! { <Hinweis ziele=ziele hand=true am_rand=true /> }
                    })
            }}

            {move || {
                let quest = quest.filter(|_| szene.get())?;
                let a = a1.clone();
                let fertig = Callback::new(move |()| a.aendere(|s| s.erfolg += 1));
                Some(
                    view! {
                        <div class="pw-szene-overlay">
                            <QuestSzene
                                quest=quest
                                ende=true
                                profil=profil
                                auto=ohne_klick
                                on_fertig=fertig
                                on_pause=on_uebersicht
                            />
                        </div>
                    },
                )
            }}
        </div>
    }
}
