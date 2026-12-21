use crate::typen::*;

/// Groß und klein ist egal, wie in Windows
pub(crate) fn gleich(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Prüft eine Bedingung. Ereignis-Bedingungen sind nur wahr, wenn das übergebene Ereignis passt;
/// Zustands-Bedingungen werden immer geprüft.
pub fn erfuellt(b: &Bedingung, s: &State, ev: Option<&Ereignis>) -> bool {
    use Bedingung as B;
    match b {
        B::Alle { alle } => alle.iter().all(|x| erfuellt(x, s, ev)),
        B::Eines { eines } => eines.iter().any(|x| erfuellt(x, s, ev)),
        B::Ereignis { ereignis, name, ziel, ort } => ev.is_some_and(|ev| {
            let passt = |soll: &Option<String>, ist: &Option<String>| {
                soll.as_ref().is_none_or(|x| ist.as_ref().is_some_and(|i| gleich(i, x)))
            };
            ev.typ == *ereignis && passt(name, &ev.name) && passt(ort, &ev.ort) && (ziel.is_none() || *ziel == ev.ziel)
        }),
        B::Existiert { existiert, typ } => {
            s.find_by_path(existiert).is_some_and(|n| typ.is_none_or(|t| n.typ == t))
        }
        B::Fehlt { fehlt } => s.find_by_path(fehlt).is_none(),
        B::ImPapierkorb { im_papierkorb: x } => {
            s.nodes.values().any(|n| n.liegt_in(root::TRASH) && (n.name == *x || n.urname.as_ref() == Some(x)))
        }
        B::Ort { ort } => s.explorer.open && gleich(&s.path_of(&s.explorer.location), ort),
        B::SpeichernOrt { speichern_ort } => {
            s.speichern.as_ref().is_some_and(|sp| gleich(&s.path_of(&sp.ort), speichern_ort))
        }
        B::EditorGespeichertUndZu { .. } => !s.programm_ist_offen("Editor") && !s.verworfen,
        B::WirdUmbenannt { wird_umbenannt: x } => s.von_ursprung(x).is_some_and(|n| {
            !n.liegt_in(root::TRASH) && (s.renaming_id.as_ref() == Some(&n.id) || n.name != *x)
        }),
        B::Umbenannt { umbenannt, zu } => {
            s.von_ursprung(umbenannt).is_some_and(|n| gleich(&s.path_of(&n.id), zu))
        }
        B::Fortschritt { fortschritt } => {
            ev.is_some_and(|ev| ev.typ == EreignisTyp::SpielFortschritt && ev.wert >= Some(*fortschritt))
        }
        B::ProgrammOffen { programm_offen } => s.programm_ist_offen(programm_offen),
        B::Fenster { fenster, zustand } => s.fenster.get(fenster).is_some_and(|f| match zustand {
            FensterLage::Minimiert => f.minimiert,
            FensterLage::Aktiv => s.aktives_fenster() == Some(fenster),
            FensterLage::Sichtbar => !f.minimiert,
            FensterLage::Gross => !f.minimiert && f.maximiert,
            FensterLage::Normal => !f.minimiert && !f.maximiert,
        }),
        B::InAblage { in_ablage } => s.clipboard.as_ref().is_some_and(|cb| {
            cb.mode == AblageArt::Copy
                && cb.ids.iter().any(|id| s.node(id).is_some_and(|n| n.herkunft.as_ref() == Some(in_ablage)))
        }),
        B::AllesMarkiert { alles_markiert } => s.find_by_path(alles_markiert).is_some_and(|ort| {
            let mut drin = s.nodes.values().filter(|n| n.liegt_in(&ort.id)).peekable();
            drin.peek().is_some() && drin.all(|n| s.selected_ids.contains(&n.id))
        }),
        B::Verschoben { verschoben, nach } => s.find_by_path(nach).is_some_and(|ort| {
            verschoben.iter().all(|p| s.nodes.values().any(|n| n.herkunft.as_ref() == Some(p) && n.liegt_in(&ort.id)))
        }),
        B::NeuerOrdner { neuer_ordner } => s.find_by_path(neuer_ordner).is_some_and(|ort| {
            s.nodes.values().any(|n| n.liegt_in(&ort.id) && n.ist_ordner() && n.herkunft.is_none())
        }),
    }
}
