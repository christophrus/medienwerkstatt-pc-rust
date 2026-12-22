//! Prüft, ob Windows Sandbox auf diesem PC möglich ist. Liest nur aus, ändert nichts, braucht keine Adminrechte.
//! Ergebnis als Rückgabewert: 0 = bereit, 1 = nicht möglich, 2 = möglich, aber noch nicht eingeschaltet.

use std::io::{IsTerminal, stdin, stdout};
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Status {
    Ok,
    Fehler,
    Warnung,
    Info,
}

impl Status {
    /// Name und Farbe
    fn anzeige(self) -> (&'static str, u8) {
        match self {
            Status::Ok => ("OK", 32),
            Status::Fehler => ("FEHLER", 31),
            Status::Warnung => ("WARNUNG", 33),
            Status::Info => ("INFO", 90),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Feature {
    An,
    Aus,
    Fehlt,
    Unbekannt,
}

/// Was über den PC ausgelesen wurde
#[derive(Clone)]
struct Pc {
    edition: String,
    build: u32,
    architektur: String,
    hypervisor: bool,
    virtualisierung: bool,
    modell: String,
    ram_gb: f64,
    kerne: u32,
    frei_gb: f64,
    feature: Feature,
}

type Zeile = (&'static str, Status, String);

/// Alle Prüfungen
fn pruefe(pc: &Pc) -> Vec<Zeile> {
    let enthaelt = |text: &str, worte: &[&str]| {
        let t = text.to_lowercase();
        worte.iter().any(|w| t.contains(w))
    };
    let gut = |ok: bool, name, wenn: String, sonst: String| {
        if ok { (name, Status::Ok, wenn) } else { (name, Status::Fehler, sonst) }
    };
    let mut z = vec![
        gut(
            enthaelt(&pc.edition, &["pro", "enterprise", "education"]),
            "Windows-Edition",
            pc.edition.clone(),
            format!("{} (Home wird nicht unterstützt)", pc.edition),
        ),
        gut(
            pc.build >= 18362,
            "Windows-Build",
            pc.build.to_string(),
            format!("{} (mindestens 18362 / Version 1903 nötig)", pc.build),
        ),
        gut(pc.architektur.contains("64"), "64-Bit-System", pc.architektur.clone(), pc.architektur.clone()),
        gut(
            pc.hypervisor || pc.virtualisierung,
            "Virtualisierung",
            if pc.hypervisor { "Hypervisor läuft bereits" } else { "Im BIOS/UEFI aktiviert" }.into(),
            "Im BIOS/UEFI deaktiviert (Intel VT-x / AMD SVM einschalten)".into(),
        ),
    ];
    if enthaelt(&pc.modell, &["virtual", "vmware", "kvm"]) {
        let text = format!("{}: Nested Virtualization am Host nötig", pc.modell);
        z.push(("Virtuelle Maschine", Status::Warnung, text));
    }
    let ram = format!("{:.1} GB", pc.ram_gb).replace('.', ",");
    z.push(match pc.ram_gb {
        8.0.. => ("Arbeitsspeicher", Status::Ok, ram),
        4.0.. => ("Arbeitsspeicher", Status::Warnung, format!("{ram} (läuft, 8 GB empfohlen)")),
        _ => ("Arbeitsspeicher", Status::Fehler, format!("{ram} (mindestens 4 GB)")),
    });
    z.push(gut(
        pc.kerne >= 2,
        "CPU-Kerne",
        format!("{} logische Kerne", pc.kerne),
        format!("{} (mindestens 2)", pc.kerne),
    ));
    let frei = format!("{:.1} GB", pc.frei_gb).replace('.', ",");
    z.push(gut(pc.frei_gb >= 1.0, "Freier Speicher C:", frei.clone(), format!("{frei} (mindestens 1 GB)")));
    let (status, text) = match pc.feature {
        Feature::An => (Status::Ok, "Aktiviert"),
        Feature::Aus => (Status::Info, "Noch nicht aktiviert – kann aktiviert werden (siehe unten)"),
        Feature::Fehlt => (Status::Fehler, "Feature nicht vorhanden (Edition unterstützt es nicht?)"),
        Feature::Unbekannt => (Status::Info, "Ließ sich nicht abfragen"),
    };
    z.push(("Sandbox-Feature", status, text.into()));
    z
}

/// Rückgabewert, Farbe und Text
fn ergebnis(zeilen: &[Zeile], feature: Feature) -> (u8, u8, String) {
    let fehler = zeilen.iter().filter(|z| z.1 == Status::Fehler).count();
    match (fehler, feature) {
        (1.., _) => (1, 31, format!("Windows Sandbox ist NICHT möglich ({fehler} Problem(e)).")),
        (_, Feature::An) => (0, 32, "Windows Sandbox ist bereit. Im Startmenü „Windows Sandbox“ starten.".into()),
        _ => (2, 33, "Windows Sandbox ist möglich, aber noch nicht aktiviert.".into()),
    }
}

#[cfg(windows)]
mod wmi_abfrage {
    use std::collections::HashMap;

    use wmi::{Variant, WMIConnection, WMIResult};

    use super::{Feature, Pc};

    fn zahl(v: Option<&Variant>) -> f64 {
        match v {
            Some(Variant::UI1(x)) => (*x).into(),
            Some(Variant::UI2(x)) => (*x).into(),
            Some(Variant::UI4(x)) => (*x).into(),
            Some(Variant::I4(x)) => (*x).into(),
            Some(Variant::UI8(x)) => *x as f64,
            // WMI liefert große Zahlen und die Build-Nummer als Text.
            Some(Variant::String(x)) => x.parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }

    fn text(v: Option<&Variant>) -> String {
        if let Some(Variant::String(s)) = v { s.trim().into() } else { String::new() }
    }

    pub fn lies() -> WMIResult<Pc> {
        const GB: f64 = (1u64 << 30) as f64;
        let wmi = WMIConnection::new()?;
        let erste = |frage: &str| -> WMIResult<HashMap<String, Variant>> {
            Ok(wmi.raw_query::<HashMap<String, Variant>>(frage)?.into_iter().next().unwrap_or_default())
        };
        let os = erste("SELECT Caption, BuildNumber, OSArchitecture FROM Win32_OperatingSystem")?;
        let cs = erste(
            "SELECT HypervisorPresent, Model, TotalPhysicalMemory, NumberOfLogicalProcessors FROM Win32_ComputerSystem",
        )?;
        let cpu = erste("SELECT VirtualizationFirmwareEnabled FROM Win32_Processor")?;
        let platte = erste("SELECT FreeSpace FROM Win32_LogicalDisk WHERE DeviceID = 'C:'")?;
        let feature =
            erste("SELECT InstallState FROM Win32_OptionalFeature WHERE Name = 'Containers-DisposableClientVM'");
        let ja = |v: Option<&Variant>| matches!(v, Some(Variant::Bool(true)));
        Ok(Pc {
            edition: text(os.get("Caption")),
            build: zahl(os.get("BuildNumber")) as u32,
            architektur: text(os.get("OSArchitecture")),
            hypervisor: ja(cs.get("HypervisorPresent")),
            virtualisierung: ja(cpu.get("VirtualizationFirmwareEnabled")),
            modell: text(cs.get("Model")),
            ram_gb: zahl(cs.get("TotalPhysicalMemory")) / GB,
            kerne: zahl(cs.get("NumberOfLogicalProcessors")) as u32,
            frei_gb: zahl(platte.get("FreeSpace")) / GB,
            feature: match feature.map(|f| zahl(f.get("InstallState")) as u32) {
                Ok(1) => Feature::An,
                Ok(2) => Feature::Aus,
                Ok(_) => Feature::Fehlt,
                Err(_) => Feature::Unbekannt,
            },
        })
    }
}

/// Farbiger Text; ohne Farbe, wenn die Ausgabe in eine Datei geht
#[cfg(windows)]
fn bunt(farbe: u8, text: &str) -> String {
    if stdout().is_terminal() { format!("\x1b[{farbe}m{text}\x1b[0m") } else { text.into() }
}

#[cfg(windows)]
fn main() -> ExitCode {
    println!("\n{}", bunt(36, "=== Windows Sandbox – Systemprüfung ==="));
    println!("PC: {}\n", std::env::var("COMPUTERNAME").unwrap_or_default());
    let code = match wmi_abfrage::lies() {
        Ok(pc) => {
            let zeilen = pruefe(&pc);
            for (name, status, detail) in &zeilen {
                let (wort, farbe) = status.anzeige();
                println!("{} {name:<20} {detail}", bunt(farbe, &format!("[{wort:<7}]")));
            }
            let (code, farbe, text) = ergebnis(&zeilen, pc.feature);
            println!("\n{}", bunt(farbe, &format!("Ergebnis: {text}")));
            if code == 2 {
                println!("Aktivieren (PowerShell als Administrator, danach Neustart):");
                println!("  Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM -All");
            }
            code
        }
        Err(e) => {
            println!("Die Angaben zu diesem PC lassen sich nicht auslesen: {e}");
            1
        }
    };
    // Bei Doppelklick bleibt das Fenster offen, bis alles gelesen ist.
    if stdin().is_terminal() {
        println!("\nWeiter mit der Eingabetaste …");
        let _ = stdin().read_line(&mut String::new());
    }
    ExitCode::from(code)
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("Dieses Programm prüft Windows-PCs.");
    ExitCode::from(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc() -> Pc {
        Pc {
            edition: "Microsoft Windows 11 Pro".into(),
            build: 26100,
            architektur: "64-Bit".into(),
            hypervisor: false,
            virtualisierung: true,
            modell: "OptiPlex".into(),
            ram_gb: 16.0,
            kerne: 8,
            frei_gb: 100.0,
            feature: Feature::An,
        }
    }

    fn code(pc: Pc) -> u8 {
        ergebnis(&pruefe(&pc), pc.feature).0
    }

    #[test]
    fn urteil() {
        assert_eq!(code(pc()), 0);
        assert_eq!(code(Pc { feature: Feature::Aus, ..pc() }), 2);
        assert_eq!(code(Pc { feature: Feature::Unbekannt, ..pc() }), 2);
        assert_eq!(code(Pc { feature: Feature::Fehlt, ..pc() }), 1);
        assert_eq!(code(Pc { edition: "Microsoft Windows 11 Home".into(), ..pc() }), 1);
        assert_eq!(code(Pc { build: 17763, ..pc() }), 1);
        assert_eq!(code(Pc { virtualisierung: false, ..pc() }), 1);
        assert_eq!(code(Pc { ram_gb: 3.0, ..pc() }), 1);
        // Warnungen halten nicht auf.
        assert_eq!(code(Pc { ram_gb: 4.0, modell: "VMware7,1".into(), ..pc() }), 0);
    }
}
