//! Erzeugt docs/Foto-Anleitung-Ilona-Klaus.pdf (Anleitung für die Posen-Fotos).

use std::path::Path;

use anyhow::Result;

use crate::pdf::{Farbe, Satz, Schnitt, Stil, Tabelle};
use crate::projekt;

const ACCENT: Farbe = (0x3b, 0x6e, 0x8f);
const SOFT: Farbe = (0xee, 0xf3, 0xf7);
const LINE: Farbe = (0xc9, 0xd6, 0xe0);
const SCHWARZ: Farbe = (0, 0, 0);
const GRAU: Farbe = (0x55, 0x55, 0x55);

const fn stil(schnitt: Schnitt, groesse: f32, zeile: f32, farbe: Farbe, vor: f32, nach: f32) -> Stil {
    Stil { schnitt, groesse, zeile, farbe, vor, nach, mitte: false }
}

const H1: Stil = stil(Schnitt::Fett, 22.0, 27.0, ACCENT, 0.0, 4.0);
const SUB: Stil = stil(Schnitt::Normal, 12.0, 16.0, GRAU, 0.0, 14.0);
const H2: Stil = stil(Schnitt::Fett, 15.0, 19.0, ACCENT, 12.0, 6.0);
const BODY: Stil = stil(Schnitt::Normal, 10.5, 15.0, SCHWARZ, 0.0, 5.0);
const BUL: Stil = Stil { nach: 3.0, ..BODY };
const BOX: Stil = Stil { nach: 0.0, ..BODY };
const CELL: Stil = stil(Schnitt::Normal, 9.5, 13.0, SCHWARZ, 0.0, 0.0);
const CELLB: Stil = Stil { schnitt: Schnitt::Fett, ..CELL };
const CAP: Stil = Stil { mitte: true, ..stil(Schnitt::Kursiv, 9.0, 12.0, GRAU, 0.0, 0.0) };

fn tabelle<'a, const N: usize>(zeilen: &[[&'a str; N]], breiten_mm: &'a [f32; N]) -> Tabelle<'a> {
    Tabelle {
        zeilen: zeilen.iter().map(|z| z.to_vec()).collect(),
        breiten_mm,
        kopf: CELLB,
        zelle: CELL,
        polster: (5.0, 4.0),
        linie: (LINE, 0.5),
        kopffarbe: SOFT,
    }
}

const POSEN_BEIDE: [[&str; 4]; 9] = [
    ["Datei-Name", "Pose", "So sieht es aus", "Wofür in der App"],
    ["…_neutral", "Neutral, zugewandt", "Schaut freundlich direkt in die Kamera, Arme locker unten.", "Standardbild, Erklären"],
    ["…_zeigt-links", "Zeigt nach links", "Ein Arm zeigt deutlich zur Seite (aus Sicht der Kamera nach links), Kopf schaut mit.", "Auf etwas im Bildschirm hinweisen"],
    ["…_zeigt-rechts", "Zeigt nach rechts", "Wie oben, zur anderen Seite.", "Auf etwas im Bildschirm hinweisen"],
    ["…_zeigt-unten", "Zeigt nach unten", "Arm zeigt schräg nach unten, Kopf leicht gesenkt.", "Hinweis auf die Taskleiste / den unteren Rand"],
    ["…_nachdenklich", "Nachdenklich", "Hand am Kinn oder Kopf leicht schief gelegt.", "„Möchtest du einen Tipp?“"],
    ["…_freut-sich", "Freut sich", "Beide Arme hoch, Kopf leicht nach oben.", "Aufgabe geschafft"],
    ["…_winkt", "Winkt", "Ein Arm erhoben wie zum Winken. Gern 2–3 Bilder mit unterschiedlicher Armhöhe.", "Begrüßung und Abschied"],
    ["…_doest", "Döst / Pause", "Kopf zur Seite geneigt, Augen-Bereich abgewandt, entspannt hängend.", "Pausenbildschirm"],
];

const POSEN_KLAUS: [[&str; 4]; 4] = [
    ["Datei-Name", "Pose", "So sieht es aus", "Wofür in der App"],
    ["klaus_huch", "Huch! (erschrocken)", "Beide Hände an den Kopf oder hochgerissen, Oberkörper leicht zurück.", "Klaus macht vor, dass Fehler passieren dürfen"],
    ["klaus_verwirrt", "Verwirrt", "Kratzt sich am Kopf (Hand an der Mütze), Kopf schief.", "„Wo war nochmal der Papierkorb?“"],
    ["klaus_erleichtert", "Erleichtert", "Schultern sinken, Kopf leicht gesenkt, Arme locker.", "„Zum Glück kann man das rückgängig machen!“"],
];

const POSEN_EXTRA: [[&str; 4]; 5] = [
    ["Datei-Name", "Motiv", "So sieht es aus", "Wofür in der App"],
    ["ilona_hand-zeigt / klaus_hand-zeigt", "Nur die Hand, zeigend", "Nahaufnahme der Hand (mit etwas Arm und Faden), schräg nach oben links zeigend – wie ein Mauszeiger.", "Die Hand der Figur zeigt beim Vormachen, wohin man klicken muss"],
    ["ilona_hand-klickt / klaus_hand-klickt", "Nur die Hand, „drückend“", "Wie oben, aber leicht nach vorn/unten geneigt, als würde sie etwas drücken.", "Klick-Moment beim Vormachen"],
    ["duo_begruessung", "Beide zusammen", "Ilona und Klaus nebeneinander, beide winken oder schauen in die Kamera.", "Startbildschirm, Profilauswahl"],
    ["duo_jubel", "Beide zusammen", "Beide freuen sich, Arme hoch.", "Station abgeschlossen, Lernpass"],
];

const AUFGABEN: [[&str; 2]; 5] = [
    ["Aufgabe", "Was ist zu tun?"],
    ["Puppenspiel", "Führt Ilona bzw. Klaus in die Pose. Achtet darauf, dass die eigenen Hände nicht im Bild sind."],
    ["Kamera", "Bedient Kamera oder Handy auf dem Stativ, löst aus, kontrolliert die Schärfe."],
    ["Licht & Hintergrund", "Baut Hintergrund und Licht auf, achtet auf Schatten und Falten."],
    ["Liste & Auswahl", "Hakt auf der Checkliste (letzte Seite) ab, was fertig ist, und sucht später das beste Foto aus."],
];

pub fn erzeuge(ziel: &Path) -> Result<()> {
    let mut s = Satz::neu()?;
    s.absatz("Fotoshooting mit Ilona & Klaus", &H1);
    s.absatz("Anleitung für die Posen-Fotos der Lernsoftware „PC-Werkstatt“", &SUB);
    let bilder = ["ilona", "klaus"].map(|n| projekt().join(format!("chars/{n}.jpg")));
    let bilder = [
        (bilder[0].as_path(), "So sieht Ilona bisher aus".to_owned()),
        (bilder[1].as_path(), "So sieht Klaus bisher aus".to_owned()),
    ];
    s.bilder(&bilder, (70.0, 56.0), &CAP)?;
    s.luft(8.0);
    s.absatz("Worum geht es?", &H2);
    s.absatz("In der Lernsoftware begleiten <b>Ilona</b> und <b>Klaus</b> die Teilnehmenden. <b>Ilona erklärt</b>, wie etwas geht, und freut sich mit. <b>Klaus lernt mit</b>: Er ist auch neu am PC, macht mal etwas falsch und zeigt, dass man das wieder reparieren kann.", &BODY);
    s.absatz("Damit die beiden in der App lebendig wirken, brauchen wir von jeder Figur mehrere Fotos in verschiedenen Haltungen („Posen“). Die bisherigen Bilder sind schön, aber zu klein und haben den Rahmen schon mit drauf.", &BODY);
    s.kasten("<b>Das Wichtigste in Kürze:</b> ruhiger, einfarbiger Hintergrund · <b>ohne</b> den Bildschirm-Rahmen · Stativ und immer gleicher Abstand · weiches Licht ohne Blitz · pro Pose 3–5 Fotos · Dateien wie in dieser Anleitung benennen.", &BOX, SOFT, ACCENT);
    s.absatz("Wer macht was? (Vorschlag)", &H2);
    s.tabelle(&tabelle(&AUFGABEN, &[45.0, 125.0]));
    s.absatz("Die Rollen können gern zwischendurch getauscht werden. Niemand muss vor die Kamera.", &BODY);
    s.neue_seite();
    s.absatz("1. Aufbau", &H2);
    s.punkte(&[
        "<b>Hintergrund:</b> einfarbig und ruhig, am besten ein glattes <b>hellgraues oder weißes</b> Tuch oder Plakat. Wenn vorhanden, geht auch ein <b>grüner Stoff (Greenscreen)</b>. Falten glatt ziehen. Wichtig: Der Hintergrund soll sich farblich deutlich von Haaren, Mütze und Kleidung abheben.",
        "<b>Kein Rahmen:</b> Bitte <b>ohne</b> den Bildschirm-förmigen Ausschnitt fotografieren. Den Rahmen zeichnet die App selbst um die Figur. So können wir die Figuren auch freistellen.",
        "<b>Abstand zum Hintergrund:</b> Die Figur etwa 1 Meter vor dem Hintergrund aufhängen, dann gibt es keine Schatten darauf.",
        "<b>Fäden:</b> Die Marionettenfäden dürfen sichtbar sein, das gehört dazu. Aber in allen Bildern ungefähr gleich.",
    ], &BUL);
    s.absatz("2. Kamera", &H2);
    s.punkte(&[
        "Kamera oder gutes Handy, immer auf einem <b>Stativ</b>. Höhe: auf <b>Augenhöhe der Figur</b>.",
        "<b>Abstand und Position mit Klebeband auf dem Boden markieren</b>, damit alle Bilder gleich groß werden.",
        "<b>Bildausschnitt:</b> Kopf und Oberkörper bis etwa zur Hüfte, wie auf den bisherigen Fotos. Rundherum etwas Platz lassen, besonders oben (für erhobene Arme). Lieber zu viel Rand als zu wenig.",
        "<b>Querformat</b>, höchste Auflösung (mindestens 2000 Pixel an der langen Seite). Format JPG in bester Qualität, wenn möglich zusätzlich RAW.",
        "<b>Kein Blitz</b>, kein Zoom, kein Filter, kein Porträt-Modus mit unscharfem Hintergrund.",
        "Schärfe auf das <b>Gesicht</b> legen. Nach den ersten Fotos am großen Bildschirm prüfen.",
    ], &BUL);
    s.absatz("3. Licht", &H2);
    s.punkte(&[
        "Weiches, gleichmäßiges Licht: Tageslicht am Fenster (keine direkte Sonne) oder zwei Lampen links und rechts schräg vorn.",
        "Keine harten Schatten im Gesicht, kein Gegenlicht.",
        "<b>Für alle Fotos dasselbe Licht</b>, also möglichst alles an einem Termin fotografieren.",
    ], &BUL);
    s.absatz("4. Beim Fotografieren", &H2);
    s.punkte(&[
        "Pro Pose <b>3–5 Fotos</b> machen, die Pose dazwischen leicht verändern. Ausgesucht wird später.",
        "Die Posen dürfen <b>deutlich und übertrieben</b> sein, wie im Puppentheater. Kleine Bilder in der App müssen sie gut erkennen lassen.",
        "Hände der Puppenspieler*innen und Personen nicht im Bild.",
        "Zum Schluss ein „Kontroll-Foto“ mit einem Zettel, auf dem Datum und Figur stehen. Das hilft beim Sortieren.",
    ], &BUL);
    s.neue_seite();
    s.absatz("5. Die Posen", &H2);
    s.absatz("<b>Für Ilona und Klaus</b> (Datei-Name beginnt mit <i>ilona_</i> bzw. <i>klaus_</i>):", &BODY);
    s.tabelle(&tabelle(&POSEN_BEIDE, &[30.0, 30.0, 62.0, 48.0]));
    s.luft(8.0);
    let t = tabelle(&POSEN_KLAUS, &[30.0, 30.0, 62.0, 48.0]);
    s.zusammenhalten(s.tabellenhoehe(&t) + BODY.zeile + BODY.nach);
    s.absatz("<b>Nur für Klaus</b> (er lernt mit und darf sich auch mal vertun):", &BODY);
    s.tabelle(&t);
    s.luft(8.0);
    let t = tabelle(&POSEN_EXTRA, &[40.0, 28.0, 56.0, 46.0]);
    s.zusammenhalten(s.tabellenhoehe(&t) + BODY.zeile + BODY.nach);
    s.absatz("<b>Hände und gemeinsame Bilder:</b>", &BODY);
    s.tabelle(&t);
    s.luft(6.0);
    s.kasten("<b>Wenn die Zeit knapp ist,</b> zuerst diese Posen: neutral, zeigt-links, zeigt-rechts, freut-sich, nachdenklich, winkt (beide), dazu klaus_huch und je eine zeigende Hand. Damit kann die App schon arbeiten.", &BOX, SOFT, ACCENT);
    s.neue_seite();
    s.absatz("6. Dateien benennen und abgeben", &H2);
    s.punkte(&[
        "Name nach dem Schema <b>figur_pose_nummer.jpg</b>, z. B. <i>ilona_winkt_01.jpg</i>, <i>klaus_huch_03.jpg</i>.",
        "Nur Kleinbuchstaben, keine Umlaute und keine Leerzeichen (ä → ae, ö → oe, ü → ue, ß → ss).",
        "Alle Fotos (auch die nicht so guten) in einen Ordner <b>posen</b> legen, darin je ein Unterordner <b>ilona</b>, <b>klaus</b> und <b>duo</b>.",
        "Die <b>beste Aufnahme</b> jeder Pose zusätzlich mit „_beste“ kennzeichnen, z. B. <i>ilona_winkt_beste.jpg</i>.",
        "Den Ordner per USB-Stick an die Software-Entwicklung geben. Die Bilder kommen dann in den Projektordner <i>chars/posen/</i>.",
    ], &BUL);
    s.absatz("Optional, wenn Lust und Zeit da ist", &H2);
    s.punkte(&[
        "<b>Kurze Videos</b> (3–5 Sekunden, ohne Ton) von „winkt“ und „freut sich“. Gleicher Aufbau wie bei den Fotos.",
        "Ein Foto vom <b>Original-Rahmen</b> (der Bildschirm-Ausschnitt) allein, von vorn und gerade. Dann kann die App ihn nachbilden.",
        "Behind-the-Scenes-Fotos vom Shooting. Personen nur mit deren Einverständnis.",
    ], &BUL);
    s.absatz("Checkliste", &H2);
    let mut zeilen = vec![["Pose", "Ilona", "Klaus"]];
    zeilen.extend(POSEN_BEIDE[1..].iter().map(|r| [r[1], "□", "□"]));
    zeilen.extend(POSEN_KLAUS[1..].iter().map(|r| [r[1], "–", "□"]));
    zeilen.extend([
        ["Hand zeigt", "□", "□"],
        ["Hand klickt", "□", "□"],
        ["Duo: Begrüßung", "□ (beide)", ""],
        ["Duo: Jubel", "□ (beide)", ""],
    ]);
    s.tabelle(&Tabelle { polster: (6.0, 3.0), ..tabelle(&zeilen, &[80.0, 40.0, 40.0]) });
    s.luft(10.0);
    s.absatz("Vielen Dank! Ihr gebt Ilona und Klaus damit ihr Gesicht in der Lernsoftware.", &CAP);
    let pdf = s.fertig("Foto-Anleitung Ilona & Klaus", "PC-Werkstatt", "PC-Werkstatt · Foto-Anleitung Ilona & Klaus")?;
    std::fs::write(ziel, pdf)?;
    println!("{}", ziel.display());
    Ok(())
}
