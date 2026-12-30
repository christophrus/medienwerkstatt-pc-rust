//! Neue Versionen aus den GitHub-Releases: suchen, laden, prüfen und die eigene Datei austauschen.
//!
//! Windows lässt eine laufende .exe umbenennen, aber nicht überschreiben. Darum heißt die alte danach
//! `PC-Werkstatt.alt-…`, und die neue bekommt ihren Namen. Sie gilt ab dem nächsten Start.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::netz::hole;

/// Wo die Releases liegen. Zum Testen lässt sich beim Bauen ein anderer Ort angeben, danach nicht mehr.
const QUELLE: &str = match option_env!("PW_UPDATE_URL") {
    Some(url) => url,
    None => "https://github.com/christophrus/medienwerkstatt-pc-rust/releases",
};
/// Nummer des Laufs auf GitHub. Selbst gebaute Programme haben keine und suchen nicht nach Updates.
const BAU: Option<&str> = option_env!("PW_BAU");
const DATEI: &str = "PC-Werkstatt.exe";
const GRENZE: u64 = 200 * 1024 * 1024;

/// Version aus `Cargo.toml` und laufende Nummer, z. B. `0.2.0-3`
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version([u32; 4]);

impl Version {
    fn lies(t: &str) -> Option<Self> {
        let (v, bau) = t.split_once('-')?;
        let mut teile = v.split('.').map(|x| x.parse().ok());
        let v = [teile.next()??, teile.next()??, teile.next()??, bau.parse().ok()?];
        teile.next().is_none().then_some(Self(v))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [a, b, c, bau] = self.0;
        write!(f, "{a}.{b}.{c}-{bau}")
    }
}

/// Eigene Version, wie sie angezeigt wird
pub fn version() -> String {
    let v = env!("CARGO_PKG_VERSION");
    BAU.map_or_else(|| v.into(), |bau| format!("{v}-{bau}"))
}

/// Inhalt von `update.json` im neuesten Release (schreibt `cargo werkzeug bauen`)
#[derive(Deserialize)]
struct Angebot {
    version: String,
    sha256: String,
}

#[derive(Clone, Serialize)]
pub struct Neu {
    version: String,
    /// Schon ausgetauscht? Sonst darf das Programm seine eigene Datei nicht ändern (z. B. schreibgeschützter Ordner).
    bereit: bool,
}

pub struct Update {
    /// Pfad beim Start. Nach dem Austausch liegt dort die neue Version.
    pub programm: Option<PathBuf>,
    pub aus: bool,
    /// Ergebnis der Suche; gesucht wird je Programmstart nur einmal.
    ergebnis: Mutex<Option<Option<Neu>>>,
}

impl Update {
    pub fn neu(aus: bool) -> Self {
        Self { programm: std::env::current_exe().ok(), aus, ergebnis: Mutex::new(None) }
    }

    /// Dauert so lange wie das Laden, also nicht im Fenster-Thread aufrufen. Ohne Netz passiert einfach nichts.
    pub fn suche(&self) -> Option<Neu> {
        let mut ergebnis = self.ergebnis.lock().unwrap_or_else(|e| e.into_inner());
        ergebnis.get_or_insert_with(|| self.suche_wirklich().unwrap_or(None)).clone()
    }

    fn suche_wirklich(&self) -> io::Result<Option<Neu>> {
        let (Some(eigene), Some(programm), false) = (Version::lies(&version()), &self.programm, self.aus) else {
            return Ok(None);
        };
        raeume_auf(programm);
        let mut json = vec![];
        hole(&format!("{QUELLE}/latest/download/update.json"), 64 * 1024, &mut json)?;
        let angebot: Angebot = serde_json::from_slice(&json)?;
        let Some(neue) = Version::lies(&angebot.version).filter(|v| *v > eigene) else { return Ok(None) };
        let url = format!("{QUELLE}/download/v{neue}/{DATEI}");
        let bereit = tausche(programm, &angebot.sha256, |ziel| hole(&url, GRENZE, ziel)).is_ok();
        Ok(Some(Neu { version: neue.to_string(), bereit }))
    }
}

fn daneben(programm: &Path, art: &str) -> PathBuf {
    programm.with_extension(format!("{art}-{}", std::process::id()))
}

/// Schreibt mit und bildet dabei die Prüfsumme
struct Pruefer<W>(W, Sha256);

impl<W: Write> Write for Pruefer<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = self.0.write(b)?;
        self.1.update(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

/// Lädt die neue Datei neben die alte und tauscht erst, wenn sie vollständig und unverändert da ist.
fn tausche(
    programm: &Path,
    sha256: &str,
    lade: impl FnOnce(&mut Pruefer<BufWriter<File>>) -> io::Result<()>,
) -> io::Result<()> {
    let (neu, alt) = (daneben(programm, "neu"), daneben(programm, "alt"));
    let versuch = || {
        let mut ziel = Pruefer(BufWriter::new(File::create(&neu)?), Sha256::new());
        lade(&mut ziel)?;
        let Pruefer(datei, summe) = ziel;
        datei.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        let summe: String = summe.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if !summe.eq_ignore_ascii_case(sha256) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Prüfsumme stimmt nicht"));
        }
        fs::rename(programm, &alt)?;
        fs::rename(&neu, programm).inspect_err(|_| {
            let _ = fs::rename(&alt, programm);
        })
    };
    versuch().inspect_err(|_| {
        let _ = fs::remove_file(&neu);
    })
}

/// Entfernt, was frühere Updates übrig gelassen haben. Eine noch laufende alte Version bleibt bis zum nächsten Mal.
fn raeume_auf(programm: &Path) {
    let (Some(ordner), Some(stamm)) = (programm.parent(), programm.file_stem().and_then(|s| s.to_str())) else { return };
    for e in fs::read_dir(ordner).into_iter().flatten().flatten() {
        let name = e.file_name();
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix(stamm)) else { continue };
        let nummer = |art: &str| rest.strip_prefix(art).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        // Ein zweites Programm lädt vielleicht gerade.
        let liegt_lange = || {
            let alter = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
            alter.is_some_and(|a| a > Duration::from_secs(3600))
        };
        if nummer(".alt-") || (nummer(".neu-") && liegt_lange()) {
            let _ = fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vergleicht_versionen() {
        let v = |t| Version::lies(t).unwrap();
        assert!(v("0.2.0-10") > v("0.2.0-9"));
        assert!(v("0.10.0-1") > v("0.9.9-50"));
        assert_eq!(v("0.2.0-3").to_string(), "0.2.0-3");
        for t in ["0.2.0", "0.2-1", "0.2.0.1-1", "0.2.0-x", "../0.2.0-1", ""] {
            assert_eq!(Version::lies(t), None, "{t}");
        }
    }

    #[test]
    fn tauscht_nur_unversehrte_dateien() {
        let ordner = std::env::temp_dir().join(format!("pw-update-{}", std::process::id()));
        fs::create_dir_all(&ordner).unwrap();
        let exe = ordner.join("PC-Werkstatt.exe");
        fs::write(&exe, "alt").unwrap();
        let dateien = || fs::read_dir(&ordner).unwrap().count();
        let summe: String = Sha256::digest("neu").iter().map(|b| format!("{b:02x}")).collect();

        assert!(tausche(&exe, &summe, |z| z.write_all(b"kaputt")).is_err());
        assert!(tausche(&exe, &summe, |_| Err(io::ErrorKind::TimedOut.into())).is_err());
        assert_eq!((fs::read_to_string(&exe).unwrap().as_str(), dateien()), ("alt", 1));

        tausche(&exe, &summe, |z| z.write_all(b"neu")).unwrap();
        assert_eq!((fs::read_to_string(&exe).unwrap().as_str(), dateien()), ("neu", 2));

        // Aufräumen lässt Fremdes und frisch Geladenes liegen.
        for n in ["PC-Werkstatt.neu-1", "PC-Werkstatt.alt-kopie", "PC-Werkstatt.txt"] {
            fs::write(ordner.join(n), "").unwrap();
        }
        raeume_auf(&exe);
        assert_eq!(dateien(), 4);
        fs::remove_dir_all(&ordner).unwrap();
    }
}
