//! Kleiner Satz für Druckseiten: Absätze mit fetten und kursiven Stellen, Aufzählungen, Tabellen, Bilder.
//! Maße in Punkt (1/72 Zoll), y zählt von oben nach unten.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{Path as Linie, PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};

pub const MM: f32 = 72.0 / 25.4;
const BREITE: f32 = 210.0 * MM;
const HOEHE: f32 = 297.0 * MM;
const RAND: f32 = 20.0 * MM;
const OBEN: f32 = 18.0 * MM + INNEN;
const UNTEN: f32 = HOEHE - 20.0 * MM - INNEN;
/// Text steht etwas eingerückt, Tabellen nutzen die ganze Breite.
const INNEN: f32 = 6.0;
const SATZBREITE: f32 = BREITE - 2.0 * RAND - 2.0 * INNEN;

pub type Farbe = (u8, u8, u8);

#[derive(Clone, Copy, PartialEq)]
pub enum Schnitt {
    Normal,
    Fett,
    Kursiv,
}

struct Schrift {
    font: Font,
    data: Vec<u8>,
}

impl Schrift {
    fn lade(datei: &str) -> Result<Self> {
        let pfad = Path::new(&std::env::var("WINDIR").unwrap_or("C:/Windows".into())).join("Fonts").join(datei);
        let data = std::fs::read(&pfad).with_context(|| format!("Schrift fehlt: {}", pfad.display()))?;
        let font = Font::new(data.clone().into(), 0).context("Schrift ist nicht lesbar")?;
        Ok(Self { font, data })
    }

    /// Nummer und Breite (Anteil der Schriftgröße) jedes Zeichens
    fn zeichen(&self, text: &str) -> Vec<KrillaGlyph> {
        let f = ttf_parser::Face::parse(&self.data, 0).expect("wurde beim Laden geprüft");
        let em = f32::from(f.units_per_em());
        text.char_indices()
            .map(|(i, c)| {
                let g = f.glyph_index(c).unwrap_or_default();
                KrillaGlyph {
                    glyph_id: GlyphId::new(g.0.into()),
                    text_range: i..i + c.len_utf8(),
                    x_advance: f32::from(f.glyph_hor_advance(g).unwrap_or(0)) / em,
                    x_offset: 0.0,
                    y_offset: 0.0,
                    y_advance: 0.0,
                    location: None,
                }
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
pub struct Stil {
    pub schnitt: Schnitt,
    pub groesse: f32,
    pub zeile: f32,
    pub farbe: Farbe,
    pub vor: f32,
    pub nach: f32,
    pub mitte: bool,
}

/// Ein Stück Text in einem Schnitt auf einer Zeile
struct Stueck {
    text: String,
    schnitt: Schnitt,
    x: f32,
}

struct Zeile {
    stuecke: Vec<Stueck>,
    breite: f32,
}

pub struct Tabelle<'a> {
    pub zeilen: Vec<Vec<&'a str>>,
    pub breiten_mm: &'a [f32],
    pub kopf: Stil,
    pub zelle: Stil,
    pub polster: (f32, f32),
    pub linie: (Farbe, f32),
    pub kopffarbe: Farbe,
}

/// Seite für Seite gefüllt; am Ende kommt die Fußzeile dazu
pub struct Satz {
    schriften: [Schrift; 3],
    seiten: Vec<Vec<Malen>>,
    y: f32,
    /// Abstand, den der letzte Absatz nach unten haben möchte
    abstand: f32,
}

enum Malen {
    Text { x: f32, y: f32, groesse: f32, farbe: Farbe, schnitt: Schnitt, text: String },
    Flaeche { x: f32, y: f32, b: f32, h: f32, fuellung: Option<Farbe>, rand: Option<(Farbe, f32)> },
    Bild { x: f32, y: f32, b: f32, h: f32, bild: Image },
}

impl Satz {
    pub fn neu() -> Result<Self> {
        let schriften = [Schrift::lade("segoeui.ttf")?, Schrift::lade("segoeuib.ttf")?, Schrift::lade("segoeuii.ttf")?];
        Ok(Self { schriften, seiten: vec![vec![]], y: OBEN, abstand: 0.0 })
    }

    fn breite(&self, text: &str, schnitt: Schnitt, groesse: f32) -> f32 {
        self.schriften[schnitt as usize].zeichen(text).iter().map(|g| g.x_advance).sum::<f32>() * groesse
    }

    fn male(&mut self, m: Malen) {
        self.seiten.last_mut().expect("es gibt immer eine Seite").push(m);
    }

    pub fn neue_seite(&mut self) {
        self.seiten.push(vec![]);
        self.y = OBEN;
        self.abstand = 0.0;
    }

    pub fn luft(&mut self, h: f32) {
        self.y += self.abstand + h;
        self.abstand = 0.0;
    }

    /// Platz schaffen: Abstand einhalten und, wenn nötig, eine neue Seite beginnen
    fn platz(&mut self, vor: f32, hoehe: f32) {
        let am_anfang = self.y == OBEN;
        if !am_anfang {
            self.y += self.abstand.max(vor);
        }
        self.abstand = 0.0;
        if !am_anfang && self.y + hoehe > UNTEN {
            self.neue_seite();
        }
    }

    /// Beginnt eine neue Seite, wenn `hoehe` nicht mehr ganz auf diese passt
    pub fn zusammenhalten(&mut self, hoehe: f32) {
        if self.y + self.abstand + hoehe > UNTEN {
            self.neue_seite();
        }
    }

    /// Teilt Text mit `<b>` und `<i>` in Zeilen auf
    fn umbrechen(&self, text: &str, stil: &Stil, breite: f32) -> Vec<Zeile> {
        let mut schnitt = stil.schnitt;
        // Worte; ein Wort kann aus mehreren Schnitten bestehen („<b>Hallo</b>!“).
        let mut worte: Vec<Vec<(String, Schnitt)>> = vec![vec![]];
        for teil in text.split_inclusive('>').flat_map(|t| match t.rfind('<') {
            Some(i) => vec![&t[..i], &t[i..]],
            None => vec![t],
        }) {
            match teil {
                "<b>" => schnitt = Schnitt::Fett,
                "<i>" => schnitt = Schnitt::Kursiv,
                "</b>" | "</i>" => schnitt = stil.schnitt,
                _ => {
                    for (i, w) in teil.split(' ').enumerate() {
                        if i > 0 {
                            worte.push(vec![]);
                        }
                        if !w.is_empty() {
                            worte.last_mut().expect("nie leer").push((w.into(), schnitt));
                        }
                    }
                }
            }
        }
        let leer = self.breite(" ", Schnitt::Normal, stil.groesse);
        let mut zeilen = vec![Zeile { stuecke: vec![], breite: 0.0 }];
        for wort in worte.into_iter().filter(|w| !w.is_empty()) {
            let b: f32 = wort.iter().map(|(t, s)| self.breite(t, *s, stil.groesse)).sum();
            let z = zeilen.last_mut().expect("nie leer");
            let passt = z.stuecke.is_empty() || z.breite + leer + b <= breite;
            if !passt {
                zeilen.push(Zeile { stuecke: vec![], breite: 0.0 });
            }
            let z = zeilen.last_mut().expect("nie leer");
            if !z.stuecke.is_empty() {
                // Leerzeichen gehört zum Text, damit man ihn aus dem PDF kopieren kann.
                z.stuecke.push(Stueck { text: " ".into(), schnitt: Schnitt::Normal, x: z.breite });
                z.breite += leer;
            }
            for (t, s) in wort {
                let b = self.breite(&t, s, stil.groesse);
                z.stuecke.push(Stueck { text: t, schnitt: s, x: z.breite });
                z.breite += b;
            }
        }
        zeilen
    }

    fn male_zeilen(&mut self, zeilen: Vec<Zeile>, stil: &Stil, x: f32, y: f32, breite: f32) {
        for (i, z) in zeilen.into_iter().enumerate() {
            let x = if stil.mitte { x + (breite - z.breite) / 2.0 } else { x };
            let y = y + i as f32 * stil.zeile + stil.groesse;
            for s in z.stuecke {
                self.male(Malen::Text {
                    x: x + s.x,
                    y,
                    groesse: stil.groesse,
                    farbe: stil.farbe,
                    schnitt: s.schnitt,
                    text: s.text,
                });
            }
        }
    }

    pub fn absatz(&mut self, text: &str, stil: &Stil) {
        self.eingerueckt(text, stil, 0.0, None);
    }

    pub fn punkte(&mut self, texte: &[&str], stil: &Stil) {
        for t in texte {
            self.eingerueckt(t, stil, 12.0, Some("•"));
        }
    }

    fn eingerueckt(&mut self, text: &str, stil: &Stil, einzug: f32, punkt: Option<&str>) {
        let breite = SATZBREITE - einzug;
        let zeilen = self.umbrechen(text, stil, breite);
        self.platz(stil.vor, zeilen.len() as f32 * stil.zeile);
        let (x, y) = (RAND + INNEN, self.y);
        self.y += zeilen.len() as f32 * stil.zeile;
        self.abstand = stil.nach;
        if let Some(p) = punkt {
            let zeile = self.umbrechen(p, stil, breite);
            self.male_zeilen(zeile, stil, x, y, breite);
        }
        self.male_zeilen(zeilen, stil, x + einzug, y, breite);
    }

    /// Kasten über die ganze Breite
    pub fn kasten(&mut self, text: &str, stil: &Stil, fuellung: Farbe, rand: Farbe) {
        let b = BREITE - 2.0 * RAND;
        let zeilen = self.umbrechen(text, stil, b - 16.0);
        let h = zeilen.len() as f32 * stil.zeile + 12.0;
        self.platz(0.0, h);
        let y = self.y;
        self.male(Malen::Flaeche { x: RAND, y, b, h, fuellung: Some(fuellung), rand: Some((rand, 0.8)) });
        self.male_zeilen(zeilen, stil, RAND + 8.0, y + 6.0, b - 16.0);
        self.y += h;
    }

    /// Höhe jeder Tabellenzeile
    fn hoehen(&self, t: &Tabelle) -> Vec<f32> {
        let hoehe = |(nr, zeile): (usize, &Vec<&str>)| {
            let stil = if nr == 0 { &t.kopf } else { &t.zelle };
            let n = zeile.iter().zip(t.breiten_mm).map(|(text, b)| {
                self.umbrechen(text, stil, b * MM - 2.0 * t.polster.0).len()
            });
            n.max().unwrap_or(1) as f32 * stil.zeile + 2.0 * t.polster.1
        };
        t.zeilen.iter().enumerate().map(hoehe).collect()
    }

    pub fn tabellenhoehe(&self, t: &Tabelle) -> f32 {
        self.hoehen(t).iter().sum()
    }

    pub fn tabelle(&mut self, t: &Tabelle) {
        let hoehen = self.hoehen(t);
        let links = (BREITE - t.breiten_mm.iter().sum::<f32>() * MM) / 2.0;
        self.platz(0.0, hoehen[0] + hoehen.get(1).unwrap_or(&0.0));
        self.tabellenzeile(t, 0, hoehen[0], links);
        for (nr, h) in hoehen.iter().enumerate().skip(1) {
            if self.y + h > UNTEN {
                self.neue_seite();
                // Kopfzeile auf jeder Seite wiederholen
                self.tabellenzeile(t, 0, hoehen[0], links);
            }
            self.tabellenzeile(t, nr, *h, links);
        }
    }

    fn tabellenzeile(&mut self, t: &Tabelle, nr: usize, h: f32, links: f32) {
        let (stil, fuellung) = if nr == 0 { (&t.kopf, Some(t.kopffarbe)) } else { (&t.zelle, None) };
        let (mut x, y) = (links, self.y);
        for (text, b) in t.zeilen[nr].iter().zip(t.breiten_mm) {
            let b = b * MM;
            self.male(Malen::Flaeche { x, y, b, h, fuellung, rand: Some(t.linie) });
            let innen = b - 2.0 * t.polster.0;
            let zeilen = self.umbrechen(text, stil, innen);
            self.male_zeilen(zeilen, stil, x + t.polster.0, y + t.polster.1, innen);
            x += b;
        }
        self.y += h;
    }

    /// Bilder nebeneinander, jedes mittig in seiner Spalte, mit Unterschrift
    pub fn bilder(&mut self, bilder: &[(&Path, String)], groesse_mm: (f32, f32), stil: &Stil) -> Result<()> {
        let spalte = (BREITE - 2.0 * RAND) / bilder.len() as f32;
        let (max_b, max_h) = (groesse_mm.0 * MM, groesse_mm.1 * MM);
        self.platz(0.0, max_h + stil.zeile + 12.0);
        let y = self.y + 3.0;
        for (i, (datei, unterschrift)) in bilder.iter().enumerate() {
            let daten = std::fs::read(datei).with_context(|| datei.display().to_string())?;
            let bild = Image::from_jpeg(daten.into(), true).map_err(|e| anyhow!("{}: {e}", datei.display()))?;
            let (pb, ph) = (bild.size().0 as f32, bild.size().1 as f32);
            let faktor = (max_b / pb).min(max_h / ph);
            let (b, h) = (pb * faktor, ph * faktor);
            let links = RAND + i as f32 * spalte;
            self.male(Malen::Bild { x: links + (spalte - b) / 2.0, y: y + max_h - h, b, h, bild });
            let zeilen = self.umbrechen(unterschrift, stil, spalte);
            self.male_zeilen(zeilen, stil, links, y + max_h + 6.0, spalte);
        }
        self.y = y + max_h + stil.zeile + 9.0;
        Ok(())
    }

    /// Fertiges PDF mit Fußzeile auf jeder Seite
    pub fn fertig(mut self, titel: &str, von: &str, fuss: &str) -> Result<Vec<u8>> {
        let (groesse, farbe, y) = (8.5, (0x88, 0x88, 0x88), HOEHE - 12.0 * MM);
        for i in 0..self.seiten.len() {
            let nr = format!("Seite {}", i + 1);
            let rechts = BREITE - RAND - self.breite(&nr, Schnitt::Normal, groesse);
            for (x, text) in [(RAND, fuss.to_owned()), (rechts, nr)] {
                self.seiten[i].push(Malen::Text { x, y, groesse, farbe, schnitt: Schnitt::Normal, text });
            }
        }
        let mut doc = Document::new();
        doc.set_metadata(Metadata::new().title(titel.into()).authors(vec![von.into()]).language("de".into()));
        for seite in &self.seiten {
            let mut s = doc.start_page_with(PageSettings::from_wh(BREITE, HOEHE).context("Seitengröße")?);
            let mut flaeche = s.surface();
            seite.iter().for_each(|m| self.zeichne(&mut flaeche, m));
            flaeche.finish();
            s.finish();
        }
        doc.finish().map_err(|e| anyhow!("PDF: {e:?}"))
    }

    fn zeichne(&self, s: &mut Surface, m: &Malen) {
        let farbe = |(r, g, b): Farbe| rgb::Color::new(r, g, b).into();
        match m {
            Malen::Text { x, y, groesse, farbe: f, schnitt, text } => {
                let schrift = &self.schriften[*schnitt as usize];
                s.set_stroke(None);
                s.set_fill(Some(Fill { paint: farbe(*f), ..Default::default() }));
                let start = Point::from_xy(*x, *y);
                s.draw_glyphs(start, &schrift.zeichen(text), schrift.font.clone(), text, *groesse, false);
            }
            Malen::Flaeche { x, y, b, h, fuellung, rand } => {
                s.set_fill(fuellung.map(|f| Fill { paint: farbe(f), ..Default::default() }));
                s.set_stroke(rand.map(|(f, w)| Stroke { paint: farbe(f), width: w, ..Default::default() }));
                s.draw_path(&rechteck(*x, *y, *b, *h));
            }
            Malen::Bild { x, y, b, h, bild } => {
                s.push_transform(&Transform::from_translate(*x, *y));
                s.draw_image(bild.clone(), Size::from_wh(*b, *h).expect("Bild hat eine Größe"));
                s.pop();
            }
        }
    }
}

fn rechteck(x: f32, y: f32, b: f32, h: f32) -> Linie {
    let mut p = PathBuilder::new();
    p.push_rect(Rect::from_xywh(x, y, b, h).expect("Rechteck hat eine Größe"));
    p.finish().expect("Rechteck ist nicht leer")
}
