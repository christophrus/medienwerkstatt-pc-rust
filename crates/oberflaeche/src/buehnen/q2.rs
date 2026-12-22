//! Quest 2: Tasten finden, Namen tippen, Rücktaste, Großschreiben

use leptos::prelude::*;
use pw_kern::store::emit;
use pw_kern::typen::Ereignis;
use web_sys::KeyboardEvent;

use super::tastatur::{Bildtastatur, tastatur, tasten_id, zeichen};
use crate::helfer::frisch;

fn normalisiert(text: &str, form: &str) -> String {
    js_sys::JsString::from(text).normalize(form).into()
}

fn klein(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn gleicher_buchstabe(a: char, b: char) -> bool {
    klein(a) == klein(b)
}

/// Buchstabe ohne Akzent (é → e): So lässt sich jeder Name auf einer deutschen Tastatur tippen.
fn grundzeichen(c: char) -> char {
    match klein(c) {
        k @ ('ä' | 'ö' | 'ü' | 'ß') => k,
        'ł' => 'l',
        'ø' => 'o',
        'đ' => 'd',
        'ı' => 'i',
        '’' => '\'',
        '–' => '-',
        k => normalisiert(&k.to_string(), "NFD").chars().next().unwrap_or(k),
    }
}

/// Tasten, die auf der kleinen Bildtastatur nicht zu sehen sind
fn wegweiser(c: char) -> Option<&'static str> {
    match c {
        '0'..='9' => Some("Die Zahlen stehen auf deiner Tastatur ganz oben, über den Buchstaben."),
        '-' => Some("Den kleinen Strich findest du unten rechts, neben dem Punkt."),
        '.' => Some("Den Punkt findest du unten rechts, zwischen Komma und Strich."),
        _ => None,
    }
}

/// Der Buchstabe, der als Nächstes getippt werden soll. Wackelt nach einem falschen (`versuch` zählt mit).
fn geist(c: char, versuch: RwSignal<u32>) -> impl IntoView {
    frisch(
        move || versuch.get(),
        move |n| {
            let klasse = if n > 0 { "bn-geist bn-wackelt" } else { "bn-geist" };
            view! {
                <span class=klasse>
                    {if c == ' ' { '␣' } else { c }}
                </span>
            }
        },
    )
}

fn leise(text: &'static str) -> impl IntoView {
    view! { <div class="bn-leise">{text}</div> }
}

/// Riesiges Zeichen mit Erklärung; erscheint bei jedem Wechsel neu
fn riesig(neu: bool, gross: String, unten: String) -> impl IntoView {
    view! {
        <div class=if neu { "bn-riesig bn-riesig-neu" } else { "bn-riesig bn-riesig-leer" }>
            <span class="bn-riesig-zeichen">{gross}</span>
            <span class="bn-riesig-klein">{unten}</span>
        </div>
    }
}

// ======================================================================
// Tasten: Gedrückte Taste erscheint riesig. Erst 5 verschiedene Tasten frei
// ausprobieren, danach gezielt A, Leertaste, Enter.
// Fortschritt: 1..5 = verschiedene Tasten, 6 = A, 7 = Leertaste, 8 = Enter.
// ======================================================================

const FREIE: usize = 5;
const ZIELE: [(&str, &str); 3] = [("a", "A"), ("leer", "Leertaste"), ("enter", "Enter")];

/// Großes Zeichen und Name der Taste
fn anzeige(key: &str) -> (String, String) {
    let (gross, name) = match key {
        " " => ("␣", "Leertaste"),
        "Enter" => ("↵", "Enter"),
        "Backspace" => ("⌫", "Rücktaste"),
        "Shift" => ("⇧", "Umschalt"),
        "Tab" => ("⇥", "Tabulator"),
        "ArrowUp" => ("↑", "Pfeiltaste"),
        "ArrowDown" => ("↓", "Pfeiltaste"),
        "ArrowLeft" => ("←", "Pfeiltaste"),
        "ArrowRight" => ("→", "Pfeiltaste"),
        _ if key.chars().count() == 1 => {
            let gross = key.to_uppercase();
            let ziffer = key.starts_with(|c: char| c.is_ascii_digit());
            let name = format!("{} {gross}", if ziffer { "Zahl" } else { "Taste" });
            return (gross, name);
        }
        _ => ("•", key),
    };
    (gross.into(), name.into())
}

#[component]
pub fn Tasten() -> impl IntoView {
    // laufende Nummer und Taste
    let zeige = RwSignal::new((0u32, None::<String>));
    let frei = RwSignal::new(Vec::<String>::new());
    let treffer = RwSignal::new(0usize);

    let licht = tastatur(move |e| {
        let key = e.key();
        let id = tasten_id(&key);
        zeige.update(|z| *z = (z.0 + 1, Some(key)));
        let (n, t) = (frei.with_untracked(Vec::len), treffer.get_untracked());
        if n < FREIE {
            if !frei.with_untracked(|f| f.contains(&id)) {
                frei.update(|f| f.push(id));
                emit(Ereignis::fortschritt(n + 1));
            }
        } else if ZIELE.get(t).is_some_and(|(ziel, _)| *ziel == id) {
            treffer.set(t + 1);
            emit(Ereignis::fortschritt(FREIE + t + 1));
        }
    });
    let ziel = Memo::new(move |_| ZIELE.get(treffer.get()).filter(|_| frei.with(Vec::len) >= FREIE).copied());

    view! {
        <div class="bn-stage bn-tz">
            <div class="bn-tz-oben">
                {move || {
                    ziel.get()
                        .map(|(_, name)| {
                            view! {
                                <div class="bn-suche">
                                    "Drück diese Taste: "
                                    <b>{name}</b>
                                </div>
                            }
                        })
                }}
                {move || {
                    (treffer.get() >= ZIELE.len())
                        .then(|| view! { <div class="bn-suche">"✨ Alle gefunden!"</div> })
                }}
                {frisch(
                    move || zeige.get(),
                    |(_, key)| {
                        let (gross, name) = key
                            .as_deref()
                            .map_or(("⌨️".into(), "Drück eine Taste".into()), anzeige);
                        riesig(key.is_some(), gross, name)
                    },
                )}
            </div>
            <Bildtastatur
                markiert=Signal::derive(move || ziel.get().map(|(id, _)| id.to_string()).into_iter().collect())
                licht=licht
            />
        </div>
    }
}

// ======================================================================
// Name: den eigenen Namen Buchstabe für Buchstabe tippen.
// text {text}; Fortschritt = Prozent (1..100); 100 = Name fertig.
// Klein statt groß wird akzeptiert (mit freundlichem Hinweis).
// ======================================================================

const NAME_MAX: usize = 14;

fn namen_aufbereiten(name: &str) -> Vec<char> {
    // Nur Zeichen, die man einzeln tippen kann (kein Emoji, keine fremde Schrift)
    let tippbar =
        |c: &char| matches!(grundzeichen(*c), 'a'..='z' | 'ä' | 'ö' | 'ü' | 'ß' | '0'..='9' | ' ' | '.' | '-');
    let n: String = normalisiert(name, "NFC").chars().filter(tippbar).collect();
    let worte: Vec<&str> = n.split_whitespace().collect();
    let n = worte.join(" ");
    match n.chars().count() {
        0 => "Klaus".chars().collect(),
        1..=NAME_MAX => n.chars().collect(),
        _ => worte[0].chars().take(NAME_MAX).collect(),
    }
}

#[component]
pub fn Name(name: String) -> impl IntoView {
    let ziel = StoredValue::new(namen_aufbereiten(&name));
    let laenge = ziel.with_value(Vec::len);
    let getippt = RwSignal::new(Vec::<char>::new());
    let klein_geschrieben = RwSignal::new(false);
    let versuch = RwSignal::new(0u32);

    let licht = tastatur(move |e| {
        let da = getippt.with_untracked(Vec::len);
        let (Some(c), Some(soll)) = (zeichen(e), ziel.with_value(|z| z.get(da).copied())) else { return };
        if grundzeichen(c) != grundzeichen(soll) {
            versuch.update(|v| *v += 1);
            return;
        }
        let zu_klein = c == klein(c) && soll != klein(soll);
        if zu_klein {
            klein_geschrieben.set(true);
        }
        let neu = match () {
            () if zu_klein => klein(soll),
            () if gleicher_buchstabe(c, soll) => c,
            () => soll,
        };
        getippt.update(|g| g.push(neu));
        emit(Ereignis::text(getippt.with_untracked(|g| g.iter().collect::<String>())));
        emit(Ereignis::fortschritt(((da + 1) * 100).div_ceil(laenge)));
    });
    let n = Memo::new(move |_| getippt.with(Vec::len));
    let naechster = Memo::new(move |_| ziel.with_value(|z| z.get(n.get()).copied()));

    let kachel = move |i: usize| {
        let c = ziel.with_value(|z| z[i]);
        let klasse = move || {
            format!(
                "bn-kachel{}{}",
                if c == ' ' { " bn-kachel-leer" } else { "" },
                match n.get() {
                    n if i < n => " bn-kachel-da",
                    n if i == n => " bn-kachel-dran",
                    _ => "",
                },
            )
        };
        view! {
            <div class=klasse>
                {move || match n.get() {
                    n if i < n => getippt.with_untracked(|g| g[i]).into_any(),
                    n if i == n => geist(c, versuch).into_any(),
                    _ => ().into_any(),
                }}
            </div>
        }
    };

    view! {
        <div class="bn-stage bn-tz">
            <div class="bn-tz-oben">
                <div class=move || {
                    if naechster.get().is_none() { "bn-kacheln bn-kacheln-fertig" } else { "bn-kacheln" }
                }>{(0..laenge).map(kachel).collect_view()}</div>
                {move || match naechster.get() {
                    Some(c) => {
                        view! {
                            <div class="bn-suche">
                                "Such diesen Buchstaben: "
                                <b>{if c == ' ' { "Leertaste".into() } else { c.to_string() }}</b>
                            </div>
                            {wegweiser(grundzeichen(c)).map(leise)}
                        }
                            .into_any()
                    }
                    None => view! { <div class="bn-suche">"✨ Das ist dein Name!"</div> }.into_any(),
                }}
                {move || {
                    klein_geschrieben
                        .get()
                        .then(|| leise(
                            "Am Anfang schreibt man den Namen groß. Wie das geht, lernen wir bald. Klein ist jetzt völlig in Ordnung.",
                        ))
                }}
            </div>
            <Bildtastatur
                markiert=Signal::derive(move || {
                    naechster.get().map(|c| tasten_id(&grundzeichen(c).to_string())).into_iter().collect()
                })
                licht=licht
            />
        </div>
    }
}

// ======================================================================
// Radiergummi: Rücktaste entfernt Buchstaben, Leertaste macht Abstand.
// Start „Sommerfestxyz“ → Rücktaste ×3 → „Sommerfest“ → Leertaste + „Foto“.
// Fortschritt: 1..3 = falsche Buchstaben weg, 4 = Leertaste, 5..8 = F-o-t-o.
// ======================================================================

const WORT: &str = "Sommerfest";
const GANZ: &str = "Sommerfest Foto";
const ZU_VIEL: &str = "xyz";

/// So viele Buchstaben am Anfang stimmen schon.
fn gemeinsam(text: &str) -> usize {
    text.chars().zip(GANZ.chars()).take_while(|(a, b)| gleicher_buchstabe(*a, *b)).count()
}

/// Fortschritt für diesen Text
fn wert_von(text: &str) -> usize {
    let (n, g) = (text.chars().count(), gemeinsam(text));
    if g == n {
        3 + n.saturating_sub(WORT.len())
    } else if g >= WORT.len() {
        3usize.saturating_sub(n - WORT.len())
    } else {
        0
    }
}

#[component]
pub fn Radiergummi() -> impl IntoView {
    let text = RwSignal::new(format!("{WORT}{ZU_VIEL}"));
    let versuch = RwSignal::new(0u32);
    let hinweis = RwSignal::new(false);
    let best = StoredValue::new(0);

    let setze = move |neu: String| {
        let wert = wert_von(&neu);
        text.set(neu.clone());
        if wert > best.get_value() {
            best.set_value(wert);
            emit(Ereignis::fortschritt(wert));
        }
        emit(Ereignis::text(neu));
    };
    let licht = tastatur(move |e| {
        let mut t = text.get_untracked();
        let (n, g) = (t.chars().count(), gemeinsam(&t));
        if e.key() == "Backspace" {
            // Nur die orangen Buchstaben gehen weg. Sonst löscht eine gehaltene Taste das ganze Wort.
            if n > g {
                t.pop();
                setze(t);
            }
            hinweis.set(false);
            return;
        }
        let Some(c) = zeichen(e) else { return };
        if g == n && GANZ.chars().nth(n).is_some_and(|soll| gleicher_buchstabe(soll, c)) {
            t.push(c);
            setze(t);
            hinweis.set(false);
        } else {
            versuch.update(|v| *v += 1);
            if g < n {
                hinweis.set(true);
            }
        }
    });

    let g = Memo::new(move |_| text.with(|t| gemeinsam(t)));
    let falsch = Memo::new(move |_| text.with(|t| t.chars().count()) > g.get());
    let naechster =
        Memo::new(move |_| if falsch.get() { None } else { GANZ.chars().nth(text.with(|t| t.chars().count())) });
    let fertig = move || !falsch.get() && naechster.get().is_none();

    let kacheln = move || {
        let (t, g) = (text.get(), g.get());
        let n = t.chars().count();
        t.chars()
            .enumerate()
            .map(|(i, c)| {
                let klasse = format!(
                    "bn-kachel bn-kachel-da{}{}",
                    if c == ' ' { " bn-kachel-leer" } else { "" },
                    if i >= g { " bn-kachel-zuviel" } else { "" },
                );
                view! {
                    <div class=klasse data-tutor=(i >= g && i + 1 == n).then_some("zuviel")>
                        {(c != ' ').then_some(c)}
                    </div>
                }
            })
            .collect_view()
    };
    let suche = move || {
        let (text, taste) = match (falsch.get(), naechster.get()) {
            (true, _) => ("Die orangen Buchstaben passen nicht. Drück die Rücktaste: ", '⌫'),
            (_, Some(' ')) => ("Zwischen zwei Wörtern: die Leertaste ", '␣'),
            (_, Some(c)) => ("Tipp weiter: ", c),
            _ => return "✨ Sehr schön, zwei Wörter!".into_any(),
        };
        view! {
            {text}
            <b>{taste}</b>
        }
        .into_any()
    };

    view! {
        <div class="bn-stage bn-tz">
            <div class="bn-tz-oben">
                <div class=move || {
                    if fertig() { "bn-kacheln bn-kacheln-klein bn-kacheln-fertig" } else { "bn-kacheln bn-kacheln-klein" }
                }>
                    {kacheln}
                    {move || {
                        naechster
                            .get()
                            .map(|c| view! { <div class="bn-kachel bn-kachel-dran">{geist(c, versuch)}</div> })
                    }}
                </div>
                <div class="bn-suche">{suche}</div>
                {move || {
                    hinweis.get().then(|| leise("Erst die orangen Buchstaben mit der Rücktaste wegmachen."))
                }}
            </div>
            <Bildtastatur
                markiert=Signal::derive(move || {
                    if falsch.get() {
                        return vec!["backspace".into()];
                    }
                    naechster.get().map(|c| tasten_id(&c.to_string())).into_iter().collect()
                })
                licht=licht
            />
        </div>
    }
}

// ======================================================================
// Großschreiben: Umschalt + Buchstabe, dann Namensschild tippen, Enter.
// Fortschritt: 1, 2 = zwei große Buchstaben geübt; 3 = Schild beginnt mit
// großem Buchstaben; 4 = Enter gedrückt, Schild hängt. text {text} = Schildtext.
// ======================================================================

const SCHILD_MAX: usize = 18;

#[derive(Clone, Copy, PartialEq)]
enum Tipp {
    Umschalt,
    Anfang,
    Feststelltaste,
}

fn beginnt_gross(text: &str) -> bool {
    text.chars().next().is_some_and(|c| c != klein(c))
}

#[component]
pub fn Grossschreiben(name: String) -> impl IntoView {
    let gross = RwSignal::new(Vec::<char>::new());
    let schild = RwSignal::new(String::new());
    let haengt = RwSignal::new(false);
    let tipp = RwSignal::new(None::<Tipp>);
    let schon_gross = StoredValue::new(false);
    let beispiel = name.split_whitespace().next().unwrap_or("Ausstellung").to_string();
    let anleitung = format!(
        "Tipp den Text fürs Schild, zum Beispiel „Ausstellung“ oder „{beispiel}“. Mit Enter hängst du es auf."
    );

    let ueben_mit = move |c: char| {
        if c != klein(c) {
            gross.update(|g| g.push(c));
            tipp.set(None);
            emit(Ereignis::fortschritt(gross.with_untracked(Vec::len)));
        } else if c.to_uppercase().next() != Some(c) {
            tipp.set(Some(Tipp::Umschalt));
        }
    };
    let aendere_schild = move |f: &dyn Fn(&mut String)| {
        schild.update(f);
        emit(Ereignis::text(schild.get_untracked()));
    };
    let licht = tastatur(move |e: &KeyboardEvent| {
        if haengt.get_untracked() {
            return;
        }
        let c = zeichen(e);
        // Mit der Feststelltaste ist alles umgedreht: Erst ausschalten, vorher zählt kein Buchstabe.
        if c.is_some_and(|c| c != ' ') && e.get_modifier_state("CapsLock") {
            tipp.set(Some(Tipp::Feststelltaste));
            return;
        }
        if tipp.get_untracked() == Some(Tipp::Feststelltaste) {
            tipp.set(None);
        }
        if gross.with_untracked(Vec::len) < 2 {
            if let Some(c) = c {
                ueben_mit(c);
            }
            return;
        }
        match (e.key().as_str(), c) {
            ("Backspace", _) => aendere_schild(&|s| {
                s.pop();
            }),
            ("Enter", _) if schild.with_untracked(String::is_empty) => {}
            ("Enter", _) if schild.with_untracked(|s| beginnt_gross(s)) => {
                haengt.set(true);
                tipp.set(None);
                emit(Ereignis::fortschritt(4));
            }
            ("Enter", _) => tipp.set(Some(Tipp::Anfang)),
            (_, Some(c)) if schild.with_untracked(|s| s.chars().count() < SCHILD_MAX) => {
                aendere_schild(&|s| s.push(c));
                if schild.with_untracked(|s| s.chars().count() == 1) {
                    tipp.set(None);
                }
                if !schon_gross.get_value() && schild.with_untracked(|s| beginnt_gross(s)) {
                    schon_gross.set_value(true);
                    emit(Ereignis::fortschritt(3));
                }
            }
            _ => {}
        }
    });

    let ueben = Memo::new(move |_| gross.with(Vec::len) < 2);
    let markiert = Signal::derive(move || {
        let tasten: &[&str] = match gross.with(Vec::len) {
            0 => &["shift", "a"],
            1 => &["shift", "s"],
            _ if haengt.get() => &[],
            _ => schild.with(|s| {
                if s.is_empty() {
                    &["shift"][..]
                } else if beginnt_gross(s) && s.chars().count() > 2 {
                    &["enter"][..]
                } else {
                    &[]
                }
            }),
        };
        tasten.iter().map(|t| t.to_string()).collect::<Vec<_>>()
    });

    let uebung = move || {
        view! {
            <div class="bn-suche">"Halte die Umschalt-Taste fest und drück dazu einen Buchstaben."</div>
            {frisch(
                move || gross.with(|g| g.last().copied()),
                |letzter| match letzter {
                    Some(c) => riesig(true, c.into(), "Großer Buchstabe".into()),
                    None => riesig(false, "⇧ + a".into(), "Zum Beispiel Umschalt und A".into()),
                },
            )}
        }
    };
    let schild_tippen = move || {
        let anleitung = anleitung.clone();
        view! {
            <div class="bn-suche">
                {move || if haengt.get() { "✨ Das Schild hängt!".into() } else { anleitung.clone() }}
            </div>
            <div class=move || {
                if haengt.get() { "bn-schild-bereich bn-schild-haengt" } else { "bn-schild-bereich" }
            }>
                <div class="bn-seile">
                    <i />
                    <i />
                </div>
                <div class="bn-schild" data-tutor="schild">
                    <span>{move || schild.get()}</span>
                    {move || (!haengt.get()).then(|| view! { <span class="bn-strich" /> })}
                </div>
            </div>
        }
    };
    let tipp_text = move || {
        let text = match tipp.get()? {
            Tipp::Anfang => "Der erste Buchstabe soll groß sein: Halte dafür die Umschalt-Taste fest.",
            Tipp::Feststelltaste => {
                "Die Feststelltaste ist an. Sie liegt ganz links auf der Tastatur, über der Umschalt-Taste. Drück sie einmal, dann ist sie wieder aus."
            }
            Tipp::Umschalt => {
                "Das war ein kleiner Buchstabe. Halte zuerst Umschalt fest, dann den Buchstaben drücken."
            }
        };
        Some(leise(text))
    };

    view! {
        <div class="bn-stage bn-tz bn-tz-wand">
            <div class="bn-tz-oben">
                {move || if ueben.get() { uebung().into_any() } else { schild_tippen().into_any() }} {tipp_text}
            </div>
            <Bildtastatur markiert=markiert licht=licht />
        </div>
    }
}
