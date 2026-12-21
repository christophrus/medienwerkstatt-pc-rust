//! Abwege: Was ist schiefgegangen, und wie geht es zurück? Hier: Editor, „Speichern unter“, Umbenennen und
//! der falsche Ordner im Explorer. Was sonst noch fehlen kann, prüft [`crate::fehlt`].

use crate::bedingungen::gleich;
use crate::fehlt::{fehlt_abweg, minimiert_abweg, umgezogen_abweg};
use crate::typen::EreignisTyp as E;
use crate::typen::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Abweg {
    pub text: String,
    /// data-tutor-Ziele, auf die Rahmen und Hand zeigen
    pub ziele: Vec<String>,
    /// Gilt auch dann, wenn man gerade im falschen Ordner ist (der Rückweg führt dorthin)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vorrang: bool,
}

impl Abweg {
    pub(crate) fn neu<T: Into<String>>(text: impl Into<String>, ziele: impl IntoIterator<Item = T>) -> Self {
        Self { text: text.into(), ziele: ziele.into_iter().map(Into::into).collect(), vorrang: false }
    }
    pub(crate) fn mit_vorrang(self) -> Self {
        Self { vorrang: true, ..self }
    }
}

pub(crate) fn letzter_teil(pfad: &str) -> &str {
    pfad.rsplit('/').next().unwrap_or(pfad)
}

/// Ordner-Teil eines Pfads: „Bilder/Kuchen.jpg“ → „Bilder“
pub(crate) fn ordner_teil(pfad: &str) -> &str {
    pfad.rsplit_once('/').map_or("", |(o, _)| o)
}

/// „Kuchen.jpg“ → „Kuchen“
pub(crate) fn ohne_endung(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((n, endung)) if !endung.is_empty() => n,
        _ => name,
    }
}

/// Geht dieser Schritt nur bei offenem Editor?
pub fn braucht_editor(sch: &Schritt) -> bool {
    match &sch.bis {
        Bedingung::SpeichernOrt { .. } | Bedingung::EditorGespeichertUndZu { .. } => true,
        Bedingung::Ereignis { ereignis, .. } => matches!(
            ereignis,
            E::Text | E::EditorMenueGeoeffnet | E::SpeichernDialogGeoeffnet | E::Gespeichert | E::RueckfrageGeoeffnet
        ),
        _ => false,
    }
}

const DATEI_MENUE: [&str; 2] = ["menue:speichern-unter", "editor-menue:datei"];

/// Schritt „Rückfrage beantworten“: Alle Umwege führen zurück zum X und zur Rückfrage. So ist der Editor
/// am Ende immer zu, und der neue Satz ist gespeichert.
/// Die Texte bleiben beim Tippen gleich: Ein neuer Text würde vorgelesen und dabei die Tastatur sperren.
fn schliess_abweg(datei: &str, s: &State) -> Option<Abweg> {
    const X: &str = "fenster-schliessen:Editor";
    if s.rueckfrage.is_some() {
        return None;
    }
    if !s.programm_ist_offen("Editor") {
        return s.verworfen.then(|| Abweg::neu(
            format!("Hoppla, jetzt wurde nicht gespeichert, und dein neuer Satz ist weg. Das macht nichts, wir holen ihn zurück! Mach einen Doppelklick auf „{datei}“."),
            [format!("element:{datei}"), "taskleiste:Explorer".into()],
        ));
    }
    Some(if s.verworfen {
        Abweg::neu(
            "Hoppla, hier fehlt dein neuer Satz. Klick unter den Text und tippe noch mal: Eintritt frei. Danach klick oben rechts auf das X, und dann auf „Speichern“.",
            [if s.text_fertig() { X } else { "editor-textfeld" }],
        )
    } else if s.editor_geaendert() {
        Abweg::neu("Hoppla, die Frage ist wieder zu. Klick noch mal oben rechts auf das X, und dann auf „Speichern“.", [X])
    } else {
        Abweg::neu("Hoppla, der Editor ist noch offen. Gespeichert ist schon alles. Klick jetzt oben rechts auf das X.", [X])
    })
}

pub fn editor_abweg(l: &Lektion, sch: &Schritt, s: &State) -> Option<Abweg> {
    if !braucht_editor(sch) {
        return None;
    }
    /// Pfad, unter dem gespeichert werden soll, und (falls vorgegeben) der Dateiname
    fn speicherziel(b: &Bedingung) -> Option<(&str, Option<&str>)> {
        match b {
            Bedingung::SpeichernOrt { speichern_ort } => Some((speichern_ort, None)),
            Bedingung::Ereignis { ereignis: E::Gespeichert, ort: Some(ort), name, .. } => Some((ort, name.as_deref())),
            _ => None,
        }
    }
    let speichert = sch.bis.ist_ereignis(E::Gespeichert);
    // Datei, um die es in der Lektion geht (wenn sie schon gespeichert ist)
    let datei = l.start.inhalte.keys().next().map(|p| letzter_teil(p));

    if s.ist_minimiert("Editor") && s.rueckfrage.is_none() {
        return Some(minimiert_abweg("Editor"));
    }
    if matches!(sch.bis, Bedingung::EditorGespeichertUndZu { .. }) {
        return schliess_abweg(datei.unwrap_or(""), s);
    }
    if !s.programm_ist_offen("Editor") {
        return Some(match datei {
            Some(d) => Abweg::neu(
                format!("Hoppla, der Editor ist zu. Das macht nichts! Mach einen Doppelklick auf „{d}“, dann geht die Datei wieder auf."),
                [format!("element:{d}"), "taskleiste:Explorer".into()],
            ),
            None => Abweg::neu(
                "Hoppla, der Editor ist zu, und der Text ist weg. Das macht nichts! Öffne den Editor noch mal mit dem Startknopf und schreib deinen Text neu.",
                ["startmenue:Editor", "startknopf"],
            ),
        });
    }
    if s.rueckfrage.is_some() {
        return None;
    }

    // ---------- Speichern am richtigen Ort ----------
    if let Some((ziel, soll)) = speicherziel(&sch.bis) {
        let teile: Vec<_> = ziel.split('/').collect();
        if let Some(sp) = &s.speichern {
            let hier = s.path_of(&sp.ort);
            if gleich(&hier, ziel) {
                return None;
            }
            if ziel.starts_with(&format!("{hier}/")) {
                // Schon auf dem richtigen Weg. Beim Ordner-Schritt sagt das der Schritttext selbst.
                if !speichert {
                    return None;
                }
                let naechster = teile[hier.split('/').count()];
                return Some(Abweg::neu(
                    format!("Hoppla, hier ist noch nicht der richtige Platz. Öffne erst den Ordner „{naechster}“ mit einem Doppelklick."),
                    [format!("speichern-ordner:{naechster}")],
                ));
            }
            // „Speichern unter“ beginnt immer bei den Dokumenten: Im ersten Ordner-Schritt ist das kein Abweg.
            if hier == "Dokumente" && teile.len() == 1 {
                return None;
            }
            let name = s.node(&sp.ort).map_or("", |n| &n.name);
            return Some(Abweg::neu(
                format!("Hoppla, du bist gerade bei „{name}“. Das macht nichts! Klick im Fenster links auf „{}“.", teile[0]),
                [format!("speichern-seitenleiste:{}", teile[0])],
            ));
        }
        let Some(n) = s.editor_datei() else {
            return Some(Abweg::neu(
                "Hoppla, das Fenster zum Speichern ist zu. Das macht nichts! Klick oben im Editor auf „Datei“ und dann auf „Speichern unter …“.",
                DATEI_MENUE,
            ));
        };
        if let Some(platz) = n.parent_id.as_ref().map(|p| s.path_of(p)).filter(|p| !gleich(p, ziel)) {
            return Some(Abweg::neu(
                format!(
                    "Hoppla, „{}“ liegt jetzt bei „{}“. Sie soll aber in den Ordner „{}“. Das macht nichts! Klick oben im Editor auf „Datei“ und dann auf „Speichern unter …“.",
                    n.name, letzter_teil(&platz), letzter_teil(ziel),
                ),
                DATEI_MENUE,
            ));
        }
        if let Some(soll) = soll.filter(|x| !gleich(&n.name, x)) {
            return Some(Abweg::neu(
                format!(
                    "Hoppla, die Datei heißt jetzt „{}“. Sie soll aber „{}“ heißen. Das macht nichts! Klick oben im Editor auf „Datei“ und dann auf „Speichern unter …“.",
                    n.name, ohne_endung(soll),
                ),
                DATEI_MENUE,
            ));
        }
    }

    // ---------- Nichts zu speichern (z. B. nach „Nicht speichern“ neu geöffnet) ----------
    (datei.is_some() && !s.editor_geaendert() && sch.bis.ist_ereignis(E::RueckfrageGeoeffnet)).then(|| {
        Abweg::neu(
            "Hoppla, es ist schon alles gespeichert. Dann fragt der Computer nicht. Schreib noch etwas dazu, zum Beispiel: Bis bald! Danach klick auf das X.",
            ["editor-textfeld"],
        )
    })
}

/// Um welche Datei geht es in diesem Umbenennen-Schritt (ursprünglicher Name)?
fn umbenenn_datei(b: &Bedingung) -> Option<&str> {
    match b {
        Bedingung::Umbenannt { umbenannt, .. } => Some(umbenannt),
        Bedingung::WirdUmbenannt { wird_umbenannt } => Some(wird_umbenannt),
        Bedingung::Eines { eines } => eines.iter().find_map(umbenenn_datei),
        _ => None,
    }
}

/// Umbenennen: Foto gelöscht, falsches Foto erwischt, vertippt oder Namensfeld wieder zu.
/// `nr` = Nummer des Schritts in der Lektion
pub fn umbenenn_abweg(l: &Lektion, nr: usize, s: &State) -> Option<Abweg> {
    let sch = &l.schritte[nr];
    let alt = umbenenn_datei(&sch.bis)?;
    let datei = s.von_ursprung(alt)?;
    let element = format!("element:{}", datei.name);

    if datei.liegt_in(root::TRASH) {
        return Some(
            Abweg::neu(
                format!("Hoppla, das Foto liegt jetzt im Papierkorb. Das macht nichts, wir holen es zurück! Klick links auf „Papierkorb“. Mach dort einen Rechtsklick auf „{}“ und klick auf „Wiederherstellen“.", datei.name),
                ["menue:wiederherstellen", &element, "seitenleiste:Papierkorb", "desktop:Papierkorb"],
            )
            .mit_vorrang(),
        );
    }
    if let Some(a) = umgezogen_abweg(datei, s) {
        return Some(a);
    }

    // ---------- Ein anderes Element erwischt ----------
    let umbenennungen = |schritte: &'_ [Schritt]| -> Vec<(String, String)> {
        let paar = |x: &Schritt| match &x.bis {
            Bedingung::Umbenannt { umbenannt, zu } => Some((umbenannt.clone(), zu.clone())),
            _ => None,
        };
        schritte.iter().filter_map(paar).collect()
    };
    let (davor, alle) = (umbenennungen(&l.schritte[..nr]), umbenennungen(&l.schritte));
    // Neuer Name, den ein früherer Schritt diesem Element gegeben hat, sonst der ursprüngliche
    let richtig = |urname: &str| {
        davor.iter().find(|(u, _)| u == urname).map_or(urname.to_string(), |(_, zu)| letzter_teil(zu).to_string())
    };
    let falsch = s.nodes.values().find_map(|n| {
        let urname = n.urname.as_ref()?;
        let daneben = n.id != datei.id
            && !n.liegt_in(root::TRASH)
            && !gleich(&n.name, &richtig(urname))
            // Ein späteres Foto schon richtig benannt: prima, das ist kein Abweg
            && !alle.iter().any(|(u, zu)| u == urname && gleich(&s.path_of(&n.id), zu));
        daneben.then(|| (n, richtig(urname)))
    });
    if let Some((n, soll)) = falsch {
        return Some(Abweg::neu(
            format!(
                "Hoppla, das war ein anderes Foto. Es heißt jetzt „{}“. Das macht nichts! Mach einen Rechtsklick darauf, klick auf „Umbenennen“, tippe {} und drück Enter.",
                n.name, ohne_endung(&soll),
            ),
            if s.renaming_id.as_ref() == Some(&n.id) {
                vec!["umbenennen-feld".to_string()]
            } else {
                vec!["menue:umbenennen".into(), format!("element:{}", n.name)]
            },
        ));
    }
    if s.renaming_id.as_ref() == Some(&datei.id) {
        return None;
    }
    if let Some(offen) = s.renaming_id.as_ref().and_then(|id| s.node(id)) {
        return Some(Abweg::neu(
            format!(
                "Hoppla, das ist „{}“, also etwas anderes. Klick auf eine freie, weiße Stelle, dann behält es seinen Namen. Danach mach einen Rechtsklick auf „{}“.",
                offen.name, datei.name,
            ),
            ["hintergrund"],
        ));
    }

    let Bedingung::Umbenannt { zu, .. } = &sch.bis else { return None };
    let ziele = ["menue:umbenennen", &element];
    if datei.urname.is_some() && datei.name != alt {
        return (!gleich(&s.path_of(&datei.id), zu)).then(|| Abweg::neu(
            format!(
                "Hoppla, das Foto heißt jetzt „{}“. Es soll aber „{}“ heißen. Das macht nichts! Mach einen Rechtsklick darauf und klick wieder auf „Umbenennen“.",
                datei.name, ohne_endung(letzter_teil(zu)),
            ),
            ziele,
        ));
    }
    // Das Namensfeld war schon offen (Schritt davor) und ist ohne neuen Namen zugegangen
    let war_offen = nr > 0 && matches!(&l.schritte[nr - 1].bis, Bedingung::WirdUmbenannt { wird_umbenannt } if wird_umbenannt == alt);
    war_offen.then(|| Abweg::neu(
        format!("Hoppla, das Feld für den Namen ist wieder zu. Das macht nichts! Mach noch mal einen Rechtsklick auf „{}“ und klick auf „Umbenennen“.", datei.name),
        ziele,
    ))
}

// ---------- Explorer: im falschen Ordner, minimiert oder zu ----------

/// Soll für diesen Schritt aufgepasst werden, dass man im Ordner bleibt? Nicht, wenn der Ortswechsel das Ziel ist.
/// Auch eine Ereignis-Bedingung mit `ort` (Speichern) zählt als Ortsangabe.
fn pruefe_ort(sch: &Schritt) -> bool {
    fn ist_ort(b: &Bedingung) -> bool {
        match b {
            Bedingung::Ort { .. } | Bedingung::Ereignis { ort: Some(_), .. } => true,
            Bedingung::Alle { alle } => alle.iter().any(ist_ort),
            _ => false,
        }
    }
    !sch.ort_egal && !ist_ort(&sch.bis)
}

/// Ordner (Pfad), in dem dieser Schritt im Explorer spielt; `None` = egal oder Explorer noch nicht gebraucht
pub fn heim_ort(l: &Lektion, nr: usize) -> Option<&str> {
    let sch = l.schritte.get(nr)?;
    if !pruefe_ort(sch) {
        return None;
    }
    let davor = || l.schritte[..nr].iter().map(|x| &x.bis);
    if !l.start.explorer_offen && !davor().any(|b| b.ist_ereignis(E::ExplorerGeoeffnet)) {
        return None;
    }
    let mut letzter = davor().filter_map(|b| match b {
        Bedingung::Ort { ort } => Some(ort),
        _ => None,
    });
    Some(letzter.next_back().unwrap_or(&l.start.ort))
}

fn explorer_abweg(l: &Lektion, nr: usize, s: &State) -> Option<Abweg> {
    // Im Editor-Schritt stört der Explorer nicht, solange der Editor offen ist
    if braucht_editor(&l.schritte[nr]) && s.programm_ist_offen("Editor") {
        return None;
    }
    let pfad = heim_ort(l, nr)?;
    let heim = s.find_by_path(pfad)?;
    if !s.explorer.open {
        return Some(Abweg::neu(
            "Hoppla, der Explorer ist zu. Das macht nichts! Klick unten in der Taskleiste auf die gelbe Mappe, dann geht er wieder auf.",
            ["taskleiste:Explorer", "desktop:Explorer"],
        ));
    }
    if s.ist_minimiert("Explorer") {
        return Some(minimiert_abweg("Explorer"));
    }
    let ort = &s.explorer.location;
    if *ort == heim.id {
        return None;
    }
    let hier = format!(
        "Hoppla, jetzt bist du im Ordner „{}“ gelandet. Das macht nichts!",
        s.node(ort).map_or("", |n| &n.name)
    );
    if heim.liegt_in(ort) {
        return Some(Abweg::neu(
            format!("{hier} Mach einen Doppelklick auf „{}“, dann bist du wieder richtig.", heim.name),
            [format!("element:{}", heim.name)],
        ));
    }
    let fach = pfad.split('/').next().unwrap_or(pfad);
    let danach = match heim.parent_id {
        Some(_) => format!(". Danach geht es weiter zu „{}“.", heim.name),
        None => ", dann bist du wieder richtig.".into(),
    };
    Some(Abweg::neu(
        format!("{hier} Klick links in der Seitenleiste auf „{fach}“{danach}"),
        [format!("seitenleiste:{fach}")],
    ))
}

/// Alles zusammen: der nächste Handgriff zurück auf den Weg, oder `None`, wenn alles passt.
pub fn abweg(l: &Lektion, nr: usize, s: &State) -> Option<Abweg> {
    let sch = l.schritte.get(nr)?;
    let datei = fehlt_abweg(l, nr, s).or_else(|| editor_abweg(l, sch, s)).or_else(|| umbenenn_abweg(l, nr, s));
    match datei {
        Some(a) if a.vorrang => Some(a),
        datei => explorer_abweg(l, nr, s).or(datei),
    }
}
