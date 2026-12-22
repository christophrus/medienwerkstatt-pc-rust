//! Zeigt die Oberfläche im Browser, nur auf diesem Computer erreichbar.

use std::fs::File;
use std::path::{Component, Path};

use anyhow::{Result, anyhow};
use tiny_http::{Header, Response, Server};

use crate::{bauen, projekt};

fn art(pfad: &Path) -> &'static str {
    match pfad.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("jpg") => "image/jpeg",
        Some("mp3") => "audio/mpeg",
        _ => "application/octet-stream",
    }
}

pub fn starte(port: u16) -> Result<()> {
    bauen::oberflaeche("vorschau")?;
    let dist = projekt().join("dist");
    let server = Server::http(("127.0.0.1", port)).map_err(|e| anyhow!("Port {port}: {e}"))?;
    println!("Vorschau: http://localhost:{port}  (Beenden mit Strg+C)");
    for anfrage in server.incoming_requests() {
        let url = anfrage.url().to_owned();
        let pfad = url.split('?').next().unwrap_or("/").trim_start_matches('/');
        let pfad = Path::new(if pfad.is_empty() { "index.html" } else { pfad });
        // Nur Dateien aus dist/, kein Weg nach draußen
        let erlaubt = pfad.components().all(|c| matches!(c, Component::Normal(_)));
        let datei = Some(dist.join(pfad)).filter(|p| erlaubt && p.is_file()).and_then(|p| File::open(p).ok());
        let kopf = |name: &str, wert: &str| Header::from_bytes(name, wert).expect("fester Text");
        // Bricht der Browser ab, ist das kein Grund aufzuhören.
        let _ = match datei {
            Some(f) => anfrage.respond(
                Response::from_file(f)
                    .with_header(kopf("Content-Type", art(pfad)))
                    .with_header(kopf("Cache-Control", "no-store")),
            ),
            None => anfrage.respond(Response::from_string("Nicht gefunden").with_status_code(404)),
        };
    }
    Ok(())
}
