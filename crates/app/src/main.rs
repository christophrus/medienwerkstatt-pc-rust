//! Das Windows-Programm: ein Fenster mit der Oberfläche und die wenigen Dinge, die nur Windows kann.
//!
//! Startparameter:
//!   --sprachlog     zeigt unten links ein Protokoll der Sprachausgabe
//!   --ohne-update   sucht nicht nach einer neuen Version
//!   --nur-desktop   nur der Übungs-Desktop, ohne Begleitung (zum Testen)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dateien;
mod netz;
mod update;

use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use update::Update;

#[tauri::command]
fn setze_vollbild(fenster: WebviewWindow, an: bool) -> Result<(), String> {
    fenster.set_fullscreen(an).map_err(|e| e.to_string())
}

#[tauri::command]
fn beende(fenster: WebviewWindow) -> Result<(), String> {
    fenster.close().map_err(|e| e.to_string())
}

/// Legt eine Datei im Ordner „Downloads“ ab. Vorhandene Dateien bleiben unberührt.
#[tauri::command(async)]
fn speichere_download(app: AppHandle, name: String, inhalt: String) -> Result<(), String> {
    let ordner = app.path().download_dir().map_err(|e| e.to_string())?;
    dateien::speichere_neu(&ordner, &name, &inhalt).map(drop).map_err(|e| e.to_string())
}

#[tauri::command]
fn version() -> String {
    update::version()
}

/// Sucht eine neue Version und richtet sie gleich ein. Läuft neben dem Fenster her.
#[tauri::command(async)]
fn suche_update(update: State<Update>) -> Option<update::Neu> {
    update.suche()
}

/// Startet die eben eingerichtete Version und beendet diese.
#[tauri::command]
fn starte_neu(app: AppHandle, update: State<Update>) -> Result<(), String> {
    let programm = update.programm.as_ref().ok_or("Programmdatei unbekannt")?;
    std::process::Command::new(programm).args(std::env::args_os().skip(1)).spawn().map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
}

/// Startseite samt den Startparametern, die die Oberfläche kennt
fn startseite(parameter: impl Iterator<Item = String>) -> String {
    let bekannt: Vec<_> = parameter
        .filter_map(|p| p.strip_prefix("--").map(str::to_owned))
        .filter(|p| matches!(p.as_str(), "sprachlog" | "nur-desktop"))
        .collect();
    if bekannt.is_empty() { "index.html".into() } else { format!("index.html?{}", bekannt.join("&")) }
}

fn starte() -> tauri::Result<()> {
    tauri::Builder::default()
        .manage(Update::neu(std::env::args().any(|p| p == "--ohne-update")))
        .invoke_handler(tauri::generate_handler![setze_vollbild, beende, speichere_download, version, suche_update, starte_neu])
        .setup(|app| {
            let seite = startseite(std::env::args().skip(1));
            // Der bloße Übungs-Desktop hat kein Menü, also auch keinen Ausgang aus dem Vollbild.
            let vollbild = !seite.contains("nur-desktop");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App(seite.into()))
                .title("PC-Werkstatt")
                .inner_size(1280.0, 800.0)
                .min_inner_size(900.0, 600.0)
                .maximized(true)
                .fullscreen(vollbild)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
}

fn main() {
    if tauri::webview_version().is_err() {
        return melde(
            "Auf diesem Computer fehlt „Microsoft Edge WebView2“. Ohne dieses Programm von Microsoft kann die PC-Werkstatt nicht starten.\n\nBitte sag deiner Betreuerin oder deinem Betreuer Bescheid.",
        );
    }
    if let Err(e) = starte() {
        melde(&format!("Die PC-Werkstatt konnte nicht starten.\n\n{e}"));
    }
}

/// Einfaches Meldungsfenster von Windows
fn melde(text: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
        let utf16 = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<_>>();
        let (text, titel) = (utf16(text), utf16("PC-Werkstatt"));
        // SAFETY: Beide Texte enden mit 0 und leben bis nach dem Aufruf.
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), titel.as_ptr(), MB_OK | MB_ICONWARNING) };
    }
    #[cfg(not(windows))]
    eprintln!("{text}");
}

#[cfg(test)]
mod tests {
    use super::startseite;

    #[test]
    fn nur_bekannte_startparameter() {
        let s = |p: &[&str]| startseite(p.iter().map(|x| x.to_string()));
        assert_eq!(s(&[]), "index.html");
        assert_eq!(s(&["--sprachlog"]), "index.html?sprachlog");
        assert_eq!(s(&["--nur-desktop", "--x&y", "sprachlog"]), "index.html?nur-desktop");
    }
}
