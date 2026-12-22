//! Erzeugt die Stimmen von Ilona und Klaus mit ElevenLabs (nur auf dem Entwickler-Rechner).
//! Der Schlüssel steht in der Umgebungsvariable ELEVENLABS_API_KEY oder in .env (nicht im Git).
//! Schon vorhandene Aufnahmen (gleicher Text, gleiche Stimme) kosten nichts noch einmal.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use pw_kern::sprechtexte::{Aufnahme, sprechtexte};
use pw_kern::typen::Sprecher;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::projekt;

#[derive(Deserialize)]
struct Konfig {
    modell: String,
    format: String,
    figuren: Map<String, Value>,
    #[serde(rename = "ohneName")]
    ohne_name: Vec<(String, String)>,
    proben: Map<String, Value>,
}

struct Auftrag {
    stimme: String,
    /// Anfrage an ElevenLabs. Reihenfolge der Felder nicht ändern: Aus ihr entsteht der Dateiname.
    body: Value,
    datei: String,
}

impl Auftrag {
    fn gesprochen(&self) -> &str {
        self.body["text"].as_str().unwrap_or_default()
    }
}

fn ziel() -> PathBuf {
    projekt().join("crates/oberflaeche/statisch/stimmen")
}
fn liste_datei() -> PathBuf {
    projekt().join("crates/kern/daten/aufnahmen.json")
}
fn proben_ordner() -> PathBuf {
    projekt().join("stimmproben")
}

impl Konfig {
    fn lade() -> Result<Self> {
        let datei = projekt().join("crates/werkzeuge/daten/stimmen.json");
        serde_json::from_str(&fs::read_to_string(&datei)?).with_context(|| datei.display().to_string())
    }

    /// Stimme der Figur; leer, solange keine gewählt ist
    fn stimme(&self, figur: &str) -> &str {
        self.figuren.get(figur).and_then(|f| f["stimme"].as_str()).unwrap_or_default()
    }

    /// Was wirklich gesprochen wird: Der Name aus dem Profil kommt in keiner Aufnahme vor.
    fn gesprochen(&self, text: &str) -> Result<String> {
        let t = self.ohne_name.iter().fold(text.to_owned(), |t, (a, b)| t.replace(a, b));
        ensure!(!t.contains('{'), "Für diesen Text fehlt eine Fassung ohne Namen (stimmen.json, ohneName): {text}");
        Ok(t)
    }

    fn auftrag(&self, figur: &str, text: &str, stimme: &str) -> Result<Auftrag> {
        let einstellungen = &self.figuren.get(figur).with_context(|| format!("{figur} fehlt in stimmen.json"))?["einstellungen"];
        let body = json!({ "text": self.gesprochen(text)?, "model_id": self.modell, "voice_settings": einstellungen });
        let hash = Sha256::digest(serde_json::to_string(&json!([stimme, self.format, body]))?);
        let kurz: String = hash[..8].iter().map(|b| format!("{b:02x}")).collect();
        Ok(Auftrag { stimme: stimme.into(), body, datei: format!("{figur}-{kurz}.mp3") })
    }

    /// Nimmt auf, was noch fehlt. Ergebnis: verbrauchtes Guthaben
    fn nimm_auf(&self, a: &Auftrag, ordner: &Path) -> Result<usize> {
        let ziel = ordner.join(&a.datei);
        if ziel.exists() {
            return Ok(0);
        }
        let probe = proben_ordner().join(&a.datei);
        if probe.exists() {
            fs::copy(probe, ziel)?;
            return Ok(0);
        }
        let url = format!("https://api.elevenlabs.io/v1/text-to-speech/{}?output_format={}", a.stimme, self.format);
        let mut antwort = ureq::post(url)
            .config()
            .http_status_as_error(false)
            .build()
            .header("xi-api-key", schluessel()?)
            .content_type("application/json")
            .send(serde_json::to_string(&a.body)?)?;
        if !antwort.status().is_success() {
            let text: String = antwort.body_mut().read_to_string()?.chars().take(400).collect();
            bail!("ElevenLabs {}: {text}", antwort.status().as_u16());
        }
        let kosten = antwort.headers().get("character-cost").and_then(|k| k.to_str().ok()?.parse().ok());
        fs::write(ziel, antwort.body_mut().with_config().limit(50 << 20).read_to_vec()?)?;
        Ok(kosten.unwrap_or_else(|| zeichen(a.gesprochen())))
    }
}

/// Schlüssel aus der Umgebung oder aus .env
fn schluessel() -> Result<String> {
    const NAME: &str = "ELEVENLABS_API_KEY";
    let aus_datei = || {
        let env = fs::read_to_string(projekt().join(".env")).ok()?;
        env.lines().find_map(|z| {
            let (name, wert) = z.trim().trim_start_matches("export ").split_once('=')?;
            (name.trim() == NAME).then(|| wert.trim().trim_matches(['"', '\'']).to_owned())
        })
    };
    let s = std::env::var(NAME).ok().filter(|s| !s.is_empty()).or_else(aus_datei).unwrap_or_default();
    ensure!(!s.is_empty(), "{NAME} fehlt (Umgebungsvariable oder .env)");
    Ok(s)
}

/// Länge wie bei ElevenLabs und im früheren Skript gezählt
fn zeichen(t: &str) -> usize {
    t.encode_utf16().count()
}

/// Wie das frühere Skript: zwei Leerzeichen Einzug und Zeilenende am Schluss
fn schreibe_json(datei: &Path, wert: &impl Serialize) -> Result<()> {
    fs::write(datei, serde_json::to_string_pretty(wert)? + "\n")?;
    Ok(())
}

pub fn proben() -> Result<()> {
    let k = Konfig::lade()?;
    fs::create_dir_all(proben_ordner())?;
    let mut fertig = vec![];
    for (figur, p) in &k.proben {
        let text = p["text"].as_str().context("Probe ohne Text")?;
        for (name, stimme) in p["stimmen"].as_object().context("Probe ohne Stimmen")? {
            let stimme = stimme.as_str().unwrap_or_default();
            let a = k.auftrag(figur, text, stimme)?;
            match k.nimm_auf(&a, &proben_ordner()) {
                Ok(kosten) => {
                    println!("{figur} · {name}: {kosten} Credits");
                    fertig.push(json!({ "figur": figur, "name": name, "stimme": stimme, "text": text, "datei": a.datei }));
                }
                Err(e) => println!("{figur} · {name}: {e:#}"),
            }
        }
    }
    schreibe_json(&proben_ordner().join("proben.json"), &fertig)
}

pub fn station(station: &str, los: bool) -> Result<()> {
    let k = Konfig::lade()?;
    let texte = sprechtexte(station).with_context(|| format!("Die Station {station} gibt es nicht."))?;
    let alle = texte
        .iter()
        .map(|t| Ok((t.sprecher, &t.text, k.auftrag(t.sprecher.id(), &t.text, k.stimme(t.sprecher.id()))?)))
        .collect::<Result<Vec<(Sprecher, &String, Auftrag)>>>()?;
    let fehlt = |a: &&Auftrag| !ziel().join(&a.datei).exists() && !proben_ordner().join(&a.datei).exists();
    let neu: Vec<_> = alle.iter().map(|(_, _, a)| a).filter(fehlt).collect();
    println!(
        "Station {station}: {} Texte, {} Zeichen. Neu aufzunehmen: {} Texte, {} Zeichen.",
        alle.len(),
        alle.iter().map(|(_, _, a)| zeichen(a.gesprochen())).sum::<usize>(),
        neu.len(),
        neu.iter().map(|a| zeichen(a.gesprochen())).sum::<usize>(),
    );
    if !los {
        return Ok(());
    }
    let offen: Vec<_> = k.figuren.keys().filter(|f| k.stimme(f).is_empty()).map(String::as_str).collect();
    ensure!(offen.is_empty(), "Noch keine Stimme gewählt für: {} (crates/werkzeuge/daten/stimmen.json)", offen.join(", "));

    let mut liste: Vec<Aufnahme> = serde_json::from_str(&fs::read_to_string(liste_datei())?)?;
    let mut summe = 0;
    for (figur, text, a) in alle {
        summe += k.nimm_auf(&a, &ziel())?;
        // Nach jeder Aufnahme sichern: Bricht es ab (Guthaben leer), geht nichts verloren
        liste.retain(|x| x.figur != figur || x.text != *text);
        liste.push(Aufnahme { figur, text: text.clone(), datei: a.datei });
        schreibe_json(&liste_datei(), &liste)?;
    }
    let gebraucht: HashSet<_> = liste.iter().map(|x| x.datei.as_str()).collect();
    for e in fs::read_dir(ziel())? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".mp3") && !gebraucht.contains(name.as_str()) {
            fs::remove_file(e.path())?;
        }
    }
    println!("Fertig. Verbraucht: {summe} Credits.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Entsteht ein anderer Dateiname als beim früheren Skript, würde alles noch einmal kostenpflichtig aufgenommen.
    #[test]
    fn dateinamen_passen_zu_den_vorhandenen_aufnahmen() {
        let k = Konfig::lade().unwrap();
        let liste: Vec<Aufnahme> = serde_json::from_str(&fs::read_to_string(liste_datei()).unwrap()).unwrap();
        assert!(!liste.is_empty());
        for x in liste {
            let f = x.figur.id();
            assert_eq!(k.auftrag(f, &x.text, k.stimme(f)).unwrap().datei, x.datei, "{}", x.text);
        }
    }

    #[test]
    fn name_wird_nie_gesprochen() {
        let k = Konfig::lade().unwrap();
        assert_eq!(k.gesprochen("Hallo {name}! Los.").unwrap(), "Hallo! Los.");
        assert!(k.gesprochen("Tschüss, {name}.").is_err());
    }
}
