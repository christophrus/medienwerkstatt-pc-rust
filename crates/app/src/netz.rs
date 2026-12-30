//! Dateien aus dem Netz holen, mit dem eingebauten Weg von Windows (WinHTTP). So gelten der Proxy und die
//! Zertifikate, die auf dem Computer eingestellt sind.

use std::ffi::c_void;
use std::io::{self, ErrorKind, Write};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Networking::WinHttp::*;

struct Griff(*mut c_void);

impl Griff {
    fn neu(h: *mut c_void) -> io::Result<Self> {
        if h.is_null() { Err(io::Error::last_os_error()) } else { Ok(Self(h)) }
    }
}

impl Drop for Griff {
    fn drop(&mut self) {
        // SAFETY: Der Griff stammt von WinHTTP und wird nur hier geschlossen.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn klappt(ergebnis: i32) -> io::Result<()> {
    if ergebnis == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

fn utf16(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}

fn falsch(text: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, text.into())
}

/// (verschlüsselt?, Rechner, Port, Pfad)
fn zerlege(url: &str) -> Option<(bool, &str, u16, &str)> {
    let (sicher, rest) = match url.strip_prefix("https://") {
        Some(r) => (true, r),
        None => (false, url.strip_prefix("http://")?),
    };
    let (ort, pfad) = rest.split_at(rest.find('/')?);
    let (rechner, port) = match ort.split_once(':') {
        Some((r, p)) => (r, p.parse().ok()?),
        None => (ort, if sicher { 443 } else { 80 }),
    };
    Some((sicher, rechner, port, pfad))
}

/// Lädt `url` nach `ziel`. Mehr als `grenze` Bytes werden nicht angenommen.
/// Achtung: Bricht die Verbindung mittendrin ab, meldet Windows das nicht immer. Den Inhalt also selbst prüfen.
pub fn hole(url: &str, grenze: u64, ziel: &mut impl Write) -> io::Result<()> {
    let (sicher, rechner, port, pfad) = zerlege(url).ok_or_else(|| falsch("Adresse unverständlich"))?;
    let (name, rechner, get, pfad) = (utf16("PC-Werkstatt"), utf16(rechner), utf16("GET"), utf16(pfad));
    // SAFETY: Alle Texte enden mit 0 und leben bis zum Ende der Funktion; jeder Griff wird vor Gebrauch geprüft.
    // Die Griffe werden in umgekehrter Reihenfolge geschlossen.
    unsafe {
        let sitzung =
            Griff::neu(WinHttpOpen(name.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        klappt(WinHttpSetTimeouts(sitzung.0, 10_000, 10_000, 15_000, 30_000))?;
        let verbindung = Griff::neu(WinHttpConnect(sitzung.0, rechner.as_ptr(), port, 0))?;
        let schalter = if sicher { WINHTTP_FLAG_SECURE } else { 0 };
        let anfrage = Griff::neu(WinHttpOpenRequest(
            verbindung.0,
            get.as_ptr(),
            pfad.as_ptr(),
            null(),
            null(),
            null(),
            schalter,
        ))?;
        klappt(WinHttpSendRequest(anfrage.0, null(), 0, null(), 0, 0, 0))?;
        klappt(WinHttpReceiveResponse(anfrage.0, null_mut()))?;

        let (mut status, mut laenge) = (0u32, 4u32);
        klappt(WinHttpQueryHeaders(
            anfrage.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut laenge,
            null_mut(),
        ))?;
        if status != 200 {
            return Err(falsch(format!("Antwort {status}")));
        }

        let mut puffer = vec![0u8; 64 * 1024];
        let mut summe = 0u64;
        loop {
            let mut n = 0u32;
            klappt(WinHttpReadData(anfrage.0, puffer.as_mut_ptr().cast(), puffer.len() as u32, &mut n))?;
            if n == 0 {
                return Ok(());
            }
            summe += u64::from(n);
            if summe > grenze {
                return Err(falsch("Datei zu groß"));
            }
            ziel.write_all(&puffer[..n as usize])?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;

    #[test]
    fn zerlegt_adressen() {
        assert_eq!(zerlege("https://github.com/a/b"), Some((true, "github.com", 443, "/a/b")));
        assert_eq!(zerlege("http://127.0.0.1:81/x"), Some((false, "127.0.0.1", 81, "/x")));
        assert_eq!(zerlege("ftp://x/y"), None);
        assert_eq!(zerlege("https://x"), None);
    }

    /// Verschlüsselt und mit Weiterleitung, braucht Internet: `cargo test -p pc-werkstatt -- --ignored`
    #[test]
    #[ignore]
    fn laedt_von_github() {
        let mut v = vec![];
        let url = "https://github.com/christophrus/medienwerkstatt-pc-rust/releases/latest/download/Sandbox-Pruefung.exe";
        hole(url, 10 << 20, &mut v).unwrap();
        assert!(v.starts_with(b"MZ"));
    }

    fn antworte(antwort: &'static str) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/datei", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.read(&mut [0; 4096]);
            s.write_all(antwort.as_bytes()).unwrap();
        });
        url
    }

    #[test]
    fn laedt_und_begrenzt() {
        let gut = "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nHallo";
        let mut v = vec![];
        hole(&antworte(gut), 5, &mut v).unwrap();
        assert_eq!(v, b"Hallo");
        assert!(hole(&antworte(gut), 4, &mut vec![]).is_err());
        let fehlt = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        assert!(hole(&antworte(fehlt), 5, &mut vec![]).is_err());
    }
}
