//! Baut die Oberfläche (WebAssembly) und das Windows-Programm.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::json;
use sha2::{Digest, Sha256};
use wasm_bindgen_cli_support::Bindgen;

use crate::projekt;

fn cargo(args: &[&str]) -> Result<()> {
    let programm = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let ok = Command::new(programm).current_dir(projekt()).args(args).status()?.success();
    ensure!(ok, "cargo {} ist fehlgeschlagen", args.join(" "));
    Ok(())
}

fn kopiere_ordner(von: &Path, nach: &Path) -> Result<()> {
    fs::create_dir_all(nach)?;
    for e in fs::read_dir(von)? {
        let e = e?;
        let ziel = nach.join(e.file_name());
        if e.file_type()?.is_dir() {
            kopiere_ordner(&e.path(), &ziel)?;
        } else {
            fs::copy(e.path(), ziel)?;
        }
    }
    Ok(())
}

/// Oberfläche nach dist/. `profil`: „wasm“ (klein, fürs Programm) oder „vorschau“ (schnell gebaut)
pub fn oberflaeche(profil: &str) -> Result<()> {
    cargo(&["build", "-p", "pw-oberflaeche", "--target", "wasm32-unknown-unknown", "--profile", profil])?;
    let dist = projekt().join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).context("dist/ lässt sich nicht leeren")?;
    }
    kopiere_ordner(&projekt().join("crates/oberflaeche/statisch"), &dist)?;
    Bindgen::new()
        .input_path(projekt().join(format!("target/wasm32-unknown-unknown/{profil}/pw-oberflaeche.wasm")))
        .out_name("oberflaeche")
        .web(true)?
        .typescript(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(&dist)?;
    let groesse = fs::metadata(dist.join("oberflaeche_bg.wasm"))?.len();
    println!("Oberfläche fertig: dist/ ({} KB WebAssembly)", groesse / 1024);
    Ok(())
}

/// Fertige Programme nach ausgabe/
pub fn alles() -> Result<()> {
    oberflaeche("wasm")?;
    cargo(&["build", "--release", "-p", "pc-werkstatt"])?;
    cargo(&["build", "--release", "-p", "werkzeuge", "--bin", "sandbox-pruefung"])?;
    let ausgabe = projekt().join("ausgabe");
    fs::create_dir_all(&ausgabe)?;
    for (von, nach) in [("pc-werkstatt", "PC-Werkstatt"), ("sandbox-pruefung", "Sandbox-Pruefung")] {
        let ziel = ausgabe.join(format!("{nach}{}", std::env::consts::EXE_SUFFIX));
        fs::copy(projekt().join(format!("target/release/{von}{}", std::env::consts::EXE_SUFFIX)), &ziel)
            .with_context(|| format!("{} lässt sich nicht schreiben. Läuft das Programm noch?", ziel.display()))?;
        println!("{} ({} KB)", ziel.display(), fs::metadata(&ziel)?.len() / 1024);
    }
    // Nur beim Release: Daran erkennen ältere Programme die neue Version (siehe crates/app/src/update.rs).
    if let Ok(bau) = std::env::var("PW_BAU") {
        let exe = fs::read(ausgabe.join("PC-Werkstatt.exe"))?;
        let sha256: String = Sha256::digest(&exe).iter().map(|b| format!("{b:02x}")).collect();
        let angebot = json!({ "version": format!("{}-{bau}", env!("CARGO_PKG_VERSION")), "sha256": sha256 });
        fs::write(ausgabe.join("update.json"), format!("{angebot:#}\n"))?;
    }
    Ok(())
}
