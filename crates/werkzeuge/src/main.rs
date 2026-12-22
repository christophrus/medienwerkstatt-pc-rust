//! Werkzeuge für die Entwicklung. Aufruf im Projektordner: `cargo werkzeug <Befehl>`

mod bauen;
mod foto_anleitung;
mod pdf;
mod vertonen;
mod vorschau;

use std::path::PathBuf;

use anyhow::{Result, bail};

const HILFE: &str = "Aufruf: cargo werkzeug <Befehl>

  bauen                    baut ausgabe/PC-Werkstatt.exe und ausgabe/Sandbox-Pruefung.exe
  oberflaeche              baut nur die Oberfläche nach dist/
  vorschau [Port]          baut die Oberfläche und zeigt sie im Browser (http://localhost:5200)
  vertonen <Station>       zählt, was neue Aufnahmen kosten würden, z. B. vertonen q0
  vertonen <Station> --los erzeugt die fehlenden Aufnahmen (kostet Guthaben bei ElevenLabs)
  vertonen proben          nimmt Stimmproben auf (kostet Guthaben bei ElevenLabs)
  foto-anleitung [Datei]   erzeugt docs/Foto-Anleitung-Ilona-Klaus.pdf";

/// Der Projektordner
fn projekt() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("crates/werkzeuge liegt im Projekt").into()
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["bauen"] => bauen::alles(),
        ["oberflaeche"] => bauen::oberflaeche("wasm"),
        ["vorschau"] => vorschau::starte(5200),
        ["vorschau", port] => vorschau::starte(port.parse()?),
        ["vertonen", "proben"] => vertonen::proben(),
        ["vertonen", station] => vertonen::station(station, false),
        ["vertonen", station, "--los"] => vertonen::station(station, true),
        ["foto-anleitung"] => foto_anleitung::erzeuge(&projekt().join("docs/Foto-Anleitung-Ilona-Klaus.pdf")),
        ["foto-anleitung", datei] => foto_anleitung::erzeuge(datei.as_ref()),
        [] => {
            println!("{HILFE}");
            Ok(())
        }
        _ => bail!("Das kenne ich nicht: {}\n\n{HILFE}", args.join(" ")),
    }
}
