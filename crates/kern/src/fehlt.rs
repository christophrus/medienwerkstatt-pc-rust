//! Gemeinsame Prüfung für alle Desktop-Lektionen: Ist noch alles da, was der Schritt braucht?
//! Dateien und Ordner am alten Platz (`Lektion::bleibt`), das richtige Element in der Zwischenablage
//! (`Schritt::ablage`), die Fenster offen und zu sehen (`Schritt::fenster`, `Schritt::sichtbar`).
//! Immer nur ein Handgriff auf einmal: Erst zum richtigen Ordner, dann das Anklicken.

use crate::abweg::{Abweg, letzter_teil, ohne_endung, ordner_teil};
use crate::typen::EreignisTyp as E;
use crate::typen::*;

const TROST: &str = "Das macht nichts!";

struct Wort {
    der: &'static str,
    er: &'static str,
    ihn: &'static str,
}

fn wort(n: &FsNode) -> Wort {
    if n.ist_ordner() {
        Wort { der: "der Ordner", er: "Er", ihn: "ihn" }
    } else if n.icon == Some(FileIcon::Image) {
        Wort { der: "das Foto", er: "Es", ihn: "es" }
    } else {
        Wort { der: "die Datei", er: "Sie", ihn: "sie" }
    }
}

/// Setzt den Kopf („Hoppla, …“) vor den nächsten Handgriff.
fn mit_kopf(kopf: &str, weg: Abweg) -> Abweg {
    Abweg { text: format!("{kopf} {}", weg.text), ..weg }.mit_vorrang()
}

fn name_von<'a>(id: &str, s: &'a State) -> &'a str {
    s.node(id).map_or("", |n| &n.name)
}

/// Nächster Handgriff, um im Explorer zu diesem Ordner zu kommen; `None` = man ist schon da
fn weg_zu(ordner: &str, s: &State) -> Option<Abweg> {
    let taskleiste = ["taskleiste:Explorer", "desktop:Explorer"];
    if !s.explorer.open {
        return Some(Abweg::neu("Klick unten in der Taskleiste auf die gelbe Mappe, dann geht der Explorer auf.", taskleiste));
    }
    if s.aktives_fenster() != Some("Explorer") {
        return Some(Abweg::neu("Klick unten in der Taskleiste auf die gelbe Mappe, dann kommt der Explorer nach vorn.", taskleiste));
    }
    if s.explorer.location == ordner {
        return None;
    }
    let n = s.node(ordner)?;
    match &n.parent_id {
        None => Some(Abweg::neu(format!("Klick links auf „{}“.", n.name), [format!("seitenleiste:{}", n.name)])),
        Some(p) => weg_zu(p, s).or_else(|| {
            Some(Abweg::neu(format!("Mach einen Doppelklick auf „{}“.", n.name), [format!("element:{}", n.name)]))
        }),
    }
}

/// Dateien und Ordner, die an ihrem Platz bleiben müssen: gelöscht, umbenannt oder verschoben?
fn ort_abweg(l: &Lektion, s: &State) -> Option<Abweg> {
    for pfad in l.bleibt.iter().filter(|p| s.find_by_path(p).is_none()) {
        let name = letzter_teil(pfad);
        let n = s.nodes.values().find(|x| x.herkunft.as_ref() == Some(pfad));
        let (Some(n), Some(heimat)) = (n, s.find_by_path(ordner_teil(pfad))) else { continue };
        let Some(ort) = n.parent_id.as_deref() else { continue };
        let w = wort(n);
        let element = format!("element:{}", n.name);
        let mit = |kopf: String, weg: Abweg| {
            // „Speichern unter“ liegt über dem Explorer und muss erst weg
            let weg = if s.speichern.is_some() {
                Abweg::neu("Klick im Fenster unten auf „Abbrechen“.", ["speichern-abbrechen"])
            } else {
                weg
            };
            Some(mit_kopf(&kopf, weg))
        };

        if ort == root::TRASH {
            // Diese Datei soll in dieser Lektion weg
            if l.schritte.iter().any(|x| matches!(&x.bis, Bedingung::ImPapierkorb { im_papierkorb } if im_papierkorb == name)) {
                continue;
            }
            return mit(
                format!("Hoppla, {} „{}“ liegt jetzt im Papierkorb. Das macht nichts, wir holen {} zurück!", w.der, n.name, w.ihn),
                weg_zu(root::TRASH, s).unwrap_or_else(|| Abweg::neu(
                    format!("Mach einen Rechtsklick auf „{}“ und klick auf „Wiederherstellen“.", n.name),
                    ["menue:wiederherstellen", &element],
                )),
            );
        }
        if ort == heimat.id {
            let soll = if n.ist_ordner() { name } else { ohne_endung(name) };
            return mit(
                format!("Hoppla, {} heißt jetzt „{}“. {} soll aber „{soll}“ heißen. {TROST}", w.der, n.name, w.er),
                weg_zu(&heimat.id, s).unwrap_or_else(|| {
                    let text = format!("Mach einen Rechtsklick darauf, klick auf „Umbenennen“, tippe {soll} und drück Enter.");
                    if s.renaming_id.as_ref() == Some(&n.id) {
                        Abweg::neu(text, ["umbenennen-feld"])
                    } else {
                        Abweg::neu(text, ["menue:umbenennen", &element])
                    }
                }),
            );
        }
        let kopf = format!(
            "Hoppla, {} „{}“ liegt jetzt bei „{}“. {} soll aber bei „{}“ bleiben. {TROST}",
            w.der, n.name, name_von(ort, s), w.er, heimat.name,
        );
        if heimat.parent_id.is_none() && l.schritte.iter().any(|x| matches!(x.bis, Bedingung::Verschoben { .. })) {
            return mit(kopf, weg_zu(ort, s).unwrap_or_else(|| {
                Abweg::neu(format!("Zieh {} mit der Maus links auf „{}“.", w.ihn, heimat.name), [element.clone()])
            }));
        }
        if s.clipboard.as_ref().is_some_and(|cb| cb.mode == AblageArt::Cut && cb.ids.contains(&n.id)) {
            return mit(kopf, weg_zu(&heimat.id, s).unwrap_or_else(|| Abweg::neu(
                "Mach einen Rechtsklick auf eine freie, weiße Stelle und klick auf „Einfügen“.",
                ["menue:einfuegen", "hintergrund"],
            )));
        }
        return mit(kopf, weg_zu(ort, s).unwrap_or_else(|| Abweg::neu(
            format!("Mach einen Rechtsklick auf „{}“ und klick auf „Ausschneiden“.", n.name),
            ["menue:ausschneiden", &element],
        )));
    }
    None
}

/// Liegt das richtige Element in der Zwischenablage, und wurde es kopiert (nicht ausgeschnitten)?
fn ablage_abweg(sch: &Schritt, s: &State) -> Option<Abweg> {
    let gesucht = sch.ablage.as_ref()?;
    let ist_es = |n: &FsNode| n.herkunft.as_ref() == Some(gesucht);
    let cb = s.clipboard.as_ref();
    let n = cb.and_then(|cb| {
        cb.ids.iter().filter_map(|id| s.node(id)).find(|n| ist_es(n)).or_else(|| s.node(cb.ids.first()?))
    });
    let richtig = n.is_some_and(ist_es);
    let art = cb.map(|cb| cb.mode);
    if art == Some(AblageArt::Copy) && richtig {
        return None;
    }
    // Der Schritt „Kopieren“ selbst fängt mit leerer Zwischenablage an
    if art.is_none() && matches!(sch.bis, Bedingung::InAblage { .. }) {
        return None;
    }
    let soll = s.find_by_path(gesucht)?;
    let ordner = soll.parent_id.as_ref()?;
    let kopf = if art == Some(AblageArt::Cut) && richtig {
        format!("Hoppla, das war „Ausschneiden“. Dann wäre {} hier weg. {TROST} Wir nehmen lieber „Kopieren“.", wort(soll).der)
    } else if let Some(n) = n {
        format!("Hoppla, das war „{}“. Wir brauchen aber „{}“. {TROST}", n.name, soll.name)
    } else {
        format!("Hoppla, „{}“ ist nicht mehr in der Zwischenablage. {TROST} Wir kopieren noch mal.", soll.name)
    };
    Some(mit_kopf(&kopf, weg_zu(ordner, s).unwrap_or_else(|| Abweg::neu(
        format!("Mach einen Rechtsklick auf „{}“ und klick auf „Kopieren“.", soll.name),
        ["menue:kopieren".to_string(), format!("element:{}", soll.name)],
    ))))
}

struct Programm {
    ist: &'static str,
    liegt: &'static str,
    zurueck: &'static str,
    symbol: &'static str,
}

fn programm(name: &str) -> Programm {
    match name {
        "Editor" => Programm { ist: "der Editor ist", liegt: "er liegt", zurueck: "kommt er", symbol: "sein" },
        "Fotos" => Programm { ist: "die Fotos sind", liegt: "sie liegen", zurueck: "kommen sie", symbol: "ihr" },
        _ => Programm { ist: "der Explorer ist", liegt: "er liegt", zurueck: "kommt er", symbol: "sein" },
    }
}

/// Das Fenster ist minimiert: zurück über die Taskleiste
pub fn minimiert_abweg(name: &str) -> Abweg {
    let p = programm(name);
    Abweg::neu(
        format!(
            "Hoppla, {} noch da, {} nur unten in der Taskleiste. Klick dort auf {} Symbol, dann {} zurück.",
            p.ist, p.liegt, p.symbol, p.zurueck,
        ),
        [format!("taskleiste:{name}")],
    )
}

/// Sind die Fenster offen und zu sehen? Ist das Startmenü noch auf?
fn fenster_abweg(l: &Lektion, nr: usize, s: &State) -> Option<Abweg> {
    let sch = &l.schritte[nr];
    if let Some(name) = sch.fenster.iter().chain(&sch.sichtbar).find(|n| !s.programm_ist_offen(n)) {
        return Some(Abweg::neu(
            format!("Hoppla, {} zu. {TROST} Klick auf den Startknopf und dann auf die Kachel „{name}“.", programm(name).ist),
            [format!("startmenue:{name}"), "startknopf".into()],
        ));
    }
    for name in &sch.sichtbar {
        if s.ist_minimiert(name) {
            return Some(minimiert_abweg(name));
        }
        if sch.bis.ist_ereignis(E::FensterVerschoben) && s.fenster[name].maximiert {
            return Some(Abweg::neu(
                "Hoppla, das Fenster ist ganz groß. Dann kann man es nicht verschieben. Klick erst oben rechts auf den mittleren Knopf, dann wird es wieder kleiner.",
                [format!("fenster-maximieren:{name}")],
            ));
        }
    }
    // Programm soll aufgehen, ist aber schon offen und nur verdeckt
    if let Bedingung::Fenster { fenster, zustand: FensterLage::Aktiv } = &sch.bis
        && s.programm_ist_offen(fenster)
        && sch.ziel.as_ref().is_some_and(|z| z.contains(&format!("startmenue:{fenster}")))
    {
        let p = programm(fenster);
        return Some(Abweg::neu(
            format!("Hoppla, {} schon offen. Klick unten in der Taskleiste auf {} Symbol, dann {} nach vorn.", p.ist, p.symbol, p.zurueck),
            [format!("taskleiste:{fenster}")],
        ));
    }
    let nach_startmenue = nr > 0 && l.schritte[nr - 1].bis.ist_ereignis(E::StartmenueGeoeffnet);
    (nach_startmenue && !s.startmenue).then(|| {
        Abweg::neu(format!("Hoppla, das Startmenü ist wieder zu. {TROST} Klick noch mal auf den Startknopf."), ["startknopf"])
    })
}

/// Neuen Ordner anlegen und benennen: Textdokument erwischt, Ordner wieder weg, falscher Name?
fn neuer_ordner_abweg(sch: &Schritt, s: &State) -> Option<Abweg> {
    const TEXT: &str = "Mach einen Rechtsklick auf eine freie, weiße Stelle. Zeig dann auf „Neu“ und klick auf „Ordner“.";
    const ZIELE: [&str; 3] = ["menue:neu-ordner", "menue:neu", "hintergrund"];
    let neu = |pfad: &str| -> Vec<&FsNode> {
        let ort = s.find_by_path(pfad);
        s.nodes.values().filter(|n| n.herkunft.is_none() && ort.is_some_and(|o| n.liegt_in(&o.id))).collect()
    };
    match &sch.bis {
        Bedingung::NeuerOrdner { neuer_ordner } => {
            neu(neuer_ordner).iter().any(|n| n.icon == Some(FileIcon::Text)).then(|| {
                Abweg::neu(format!("Hoppla, das ist ein Textdokument geworden. Wir brauchen aber einen Ordner. {TROST} {TEXT}"), ZIELE)
            })
        }
        Bedingung::Existiert { existiert, typ: Some(NodeType::Folder) } => {
            let name = letzter_teil(existiert);
            let mut ordner = neu(ordner_teil(existiert));
            ordner.retain(|n| n.ist_ordner());
            let Some(n) = ordner.iter().find(|n| s.neu_id.as_ref() == Some(&n.id)).or(ordner.last()) else {
                return Some(Abweg::neu(format!("Hoppla, der neue Ordner ist weg. {TROST} Wir machen einfach noch einen. {TEXT}"), ZIELE));
            };
            (s.renaming_id.as_ref() != Some(&n.id)).then(|| Abweg::neu(
                format!(
                    "Hoppla, der Ordner heißt jetzt „{}“. Er soll aber „{name}“ heißen. {TROST} Mach einen Rechtsklick darauf, klick auf „Umbenennen“, tippe {name} und drück Enter.",
                    n.name,
                ),
                ["menue:umbenennen".into(), format!("element:{}", n.name), "element:neu".into()],
            ))
        }
        _ => None,
    }
}

/// Ziehen und Markieren: danebengezogen, im falschen Ordner gelandet, nicht alles markiert?
fn zieh_abweg(sch: &Schritt, s: &State) -> Option<Abweg> {
    let teile = match &sch.bis {
        Bedingung::Eines { eines } => eines.as_slice(),
        b => std::slice::from_ref(b),
    };
    let (verschoben, nach) = teile.iter().find_map(|b| match b {
        Bedingung::Verschoben { verschoben, nach } => Some((verschoben, nach)),
        _ => None,
    })?;
    let markieren = teile.iter().any(|b| matches!(b, Bedingung::AllesMarkiert { .. }));
    let ziel = s.find_by_path(nach)?;
    let heimat = s.find_by_path(ordner_teil(verschoben.first()?))?;
    let fotos: Vec<_> = s.nodes.values().filter(|n| n.herkunft.as_ref().is_some_and(|h| verschoben.contains(h))).collect();
    let fach = nach.split('/').next().unwrap_or(nach);
    let element = |n: &FsNode| format!("element:{}", n.name);

    // ---------- Woanders gelandet ----------
    let weg: Vec<_> = fotos.iter().filter(|n| !n.liegt_in(&ziel.id) && !n.liegt_in(&heimat.id)).collect();
    if let Some(erstes) = weg.first() {
        let ort = erstes.parent_id.as_deref()?;
        let viele = weg.iter().filter(|n| n.liegt_in(ort)).count() > 1;
        let im_korb = ort == root::TRASH;
        let wo = if im_korb { "im Papierkorb".into() } else { format!("bei „{}“", name_von(ort, s)) };
        let kopf = if viele {
            format!("Hoppla, die Fotos liegen jetzt {wo}. {TROST}")
        } else {
            format!("Hoppla, das Foto „{}“ liegt jetzt {wo}. {TROST}", erstes.name)
        };
        let handgriff = || match (im_korb, viele) {
            (true, true) => Abweg::neu(
                "Zieh im Weißen einen Rahmen um die Fotos. Mach dann einen Rechtsklick auf eines davon und klick auf „Wiederherstellen“.",
                ["menue:wiederherstellen".into(), element(erstes)],
            ),
            (true, false) => Abweg::neu(
                "Mach einen Rechtsklick darauf und klick auf „Wiederherstellen“.",
                ["menue:wiederherstellen".into(), element(erstes)],
            ),
            (false, true) => Abweg::neu(
                format!("Zieh im Weißen einen Rahmen um die Fotos. Fass dann eines an und zieh sie zusammen links auf „{fach}“."),
                [element(erstes)],
            ),
            (false, false) => Abweg::neu(format!("Zieh es mit der Maus links auf „{fach}“."), [element(erstes)]),
        };
        return Some(mit_kopf(&kopf, weg_zu(ort, s).unwrap_or_else(handgriff)));
    }

    let rest: Vec<_> = fotos.iter().filter(|n| n.liegt_in(&heimat.id)).collect();
    let markiert = |n: &FsNode| s.selected_ids.contains(&n.id);
    if markieren {
        if s.zug_daneben {
            return Some(Abweg::neu(
                format!("Hoppla, du hast ein Foto angefasst. {TROST} Fang lieber rechts unten im Weißen an. Dann entsteht ein Rahmen."),
                ["hintergrund"],
            ));
        }
        return rest.iter().any(|n| markiert(n)).then(|| Abweg::neu(
            format!("Hoppla, noch sind nicht alle Fotos blau. {TROST} Fang noch mal rechts unten im Weißen an und zieh den Rahmen weiter, bis nach links oben."),
            ["hintergrund"],
        ));
    }
    if verschoben.len() > 1 && !rest.iter().all(|n| markiert(n)) {
        return Some(if rest.len() > 1 {
            Abweg::neu(
                format!("Hoppla, hier sind Fotos nicht mehr blau. {TROST} Zieh noch mal im Weißen einen Rahmen um alle Fotos. Danach zieh sie zusammen links auf „{}“.", ziel.name),
                ["hintergrund"],
            )
        } else {
            Abweg::neu(
                format!("Hoppla, ein Foto ist noch hier. {TROST} Zieh es auch noch links auf „{}“.", ziel.name),
                rest.iter().map(|n| element(n)),
            )
        });
    }
    s.zug_daneben.then(|| Abweg::neu(
        format!("Hoppla, noch nicht angekommen. {TROST} Probier es noch mal: Halte die linke Maustaste gedrückt, bis „{}“ blau leuchtet. Erst dann loslassen.", ziel.name),
        rest.iter().map(|n| element(n)),
    ))
}

/// Beim Umbenennen aus Versehen in einen anderen Ordner gezogen
pub fn umgezogen_abweg(n: &FsNode, s: &State) -> Option<Abweg> {
    let heimat = s.find_by_path(ordner_teil(n.herkunft.as_ref()?))?;
    let ort = n.parent_id.as_deref()?;
    if heimat.parent_id.is_some() || ort == heimat.id {
        return None;
    }
    let w = wort(n);
    let kopf = format!("Hoppla, {} „{}“ liegt jetzt bei „{}“. {TROST}", w.der, n.name, name_von(ort, s));
    Some(mit_kopf(&kopf, weg_zu(ort, s).unwrap_or_else(|| {
        Abweg::neu(format!("Zieh {} mit der Maus links auf „{}“.", w.ihn, heimat.name), [format!("element:{}", n.name)])
    })))
}

pub fn fehlt_abweg(l: &Lektion, nr: usize, s: &State) -> Option<Abweg> {
    if s.rueckfrage.is_some() {
        return None;
    }
    let sch = &l.schritte[nr];
    ort_abweg(l, s)
        .or_else(|| ablage_abweg(sch, s))
        .or_else(|| fenster_abweg(l, nr, s))
        .or_else(|| neuer_ordner_abweg(sch, s))
        .or_else(|| zieh_abweg(sch, s))
}
