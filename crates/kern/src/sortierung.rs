//! Namen sortieren wie im Deutschen üblich: Umlaute wie ihr Grundbuchstabe, Groß- und Kleinschreibung
//! zählt erst bei Gleichstand (entspricht `localeCompare(…, 'de')` für die hier vorkommenden Zeichen).

use std::cmp::Ordering;

/// Reihenfolge der Satzzeichen; danach kommen Ziffern, dann Buchstaben
const ZEICHEN: &str = " _-–—,;:!?.…'‘’\"“”„()[]{}§@*/\\&#%`´^+<=>|~$0123456789";

fn grund(c: char) -> (&'static str, u8) {
    match c {
        'ä' => ("a", 2),
        'ö' => ("o", 2),
        'ü' => ("u", 2),
        'ß' => ("ss", 1),
        'à' | 'á' | 'â' => ("a", 1),
        'è' | 'é' | 'ê' | 'ë' => ("e", 1),
        'ì' | 'í' | 'î' | 'ï' => ("i", 1),
        'ò' | 'ó' | 'ô' => ("o", 1),
        'ù' | 'ú' | 'û' => ("u", 1),
        'ç' => ("c", 1),
        'ñ' => ("n", 1),
        _ => ("", 0),
    }
}

fn rang(c: char) -> u32 {
    match ZEICHEN.chars().position(|z| z == c) {
        Some(i) => i as u32,
        None => 1000 + c as u32,
    }
}

type Schluessel = (Vec<u32>, Vec<u8>, Vec<bool>);

fn schluessel(name: &str) -> Schluessel {
    let mut s: Schluessel = Default::default();
    for c in name.chars() {
        let gross = c.is_uppercase();
        for k in c.to_lowercase() {
            let (g, akzent) = grund(k);
            if g.is_empty() {
                s.0.push(rang(k));
            } else {
                s.0.extend(g.chars().map(rang));
            }
            s.1.push(akzent);
            s.2.push(gross);
        }
    }
    s
}

pub fn vergleiche(a: &str, b: &str) -> Ordering {
    schluessel(a).cmp(&schluessel(b))
}
