//! Dateien ablegen, ohne etwas zu überschreiben

use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Dateiname ohne Zeichen, die Windows nicht erlaubt oder die in einen anderen Ordner führen würden
fn sauber(name: &str) -> String {
    let ersetzt: String = name
        .chars()
        .map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c })
        .collect();
    let s = ersetzt.trim_matches([' ', '.']);
    if s.is_empty() { "Profil.json".into() } else { s.into() }
}

/// Speichert unter `name`; gibt es die Datei schon, wie der Browser unter „name (1)“, „name (2)“ …
pub fn speichere_neu(ordner: &Path, name: &str, inhalt: &str) -> io::Result<PathBuf> {
    std::fs::create_dir_all(ordner)?;
    let name = sauber(name);
    let (stamm, endung) = name.rsplit_once('.').map_or((name.as_str(), String::new()), |(s, e)| (s, format!(".{e}")));
    for nr in 0..1000 {
        let versuch = if nr == 0 { name.clone() } else { format!("{stamm} ({nr}){endung}") };
        let pfad = ordner.join(versuch);
        match File::create_new(&pfad) {
            Ok(mut datei) => {
                datei.write_all(inhalt.as_bytes())?;
                return Ok(pfad);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_bleibt_im_ordner() {
        assert_eq!(sauber("PC-Werkstatt Profil Jörg 2026-12-22.json"), "PC-Werkstatt Profil Jörg 2026-12-22.json");
        assert_eq!(sauber(r"..\..\boese:x.json"), "_.._boese_x.json");
        assert_eq!(sauber(" .. "), "Profil.json");
    }

    #[test]
    fn ueberschreibt_nichts() {
        let ordner = std::env::temp_dir().join(format!("pw-test-{}", std::process::id()));
        let a = speichere_neu(&ordner, "a.json", "eins").unwrap();
        let b = speichere_neu(&ordner, "a.json", "zwei").unwrap();
        assert_eq!(b.file_name().unwrap(), "a (1).json");
        assert_eq!(std::fs::read_to_string(&a).unwrap(), "eins");
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "zwei");
        std::fs::remove_dir_all(&ordner).unwrap();
    }
}
