//! Zeichnet die Symbole aus [`super::symbole`].

use leptos::prelude::*;
use pw_kern::typen::{FileIcon, FsNode, NodeType, root};

use super::symbole as s;

#[derive(Clone, Copy)]
enum Art {
    /// farbig, 48er-Raster
    Gross,
    /// einfarbige Linien, 24er-Raster
    Klein,
    /// farbig, 24er-Raster
    Bunt,
}

#[derive(Clone, Copy)]
pub struct Symbol {
    art: Art,
    inhalt: &'static str,
}

impl Symbol {
    pub const fn gross(inhalt: &'static str) -> Self {
        Self { art: Art::Gross, inhalt }
    }
    pub const fn klein(inhalt: &'static str) -> Self {
        Self { art: Art::Klein, inhalt }
    }
    pub const fn bunt(inhalt: &'static str) -> Self {
        Self { art: Art::Bunt, inhalt }
    }

    pub fn bild(self, groesse: u32) -> impl IntoView + use<> {
        self.bild_mit(groesse, None)
    }

    pub fn bild_mit(self, groesse: u32, klasse: Option<&'static str>) -> impl IntoView + use<> {
        let linien = |wert| matches!(self.art, Art::Klein).then_some(wert);
        view! {
            <svg
                class=klasse
                width=groesse
                height=groesse
                viewBox=if matches!(self.art, Art::Gross) { "0 0 48 48" } else { "0 0 24 24" }
                fill=linien("none")
                stroke=linien("currentColor")
                stroke-width=linien("1.7")
                stroke-linecap=linien("round")
                stroke-linejoin=linien("round")
                aria-hidden="true"
                inner_html=self.inhalt
            />
        }
    }
}

pub fn symbol_fuer(n: &FsNode) -> Symbol {
    match (n.typ, n.icon) {
        (NodeType::Folder, _) => s::FOLDER,
        (_, Some(FileIcon::Image)) => s::IMAGE,
        (_, Some(FileIcon::Text)) => s::TEXT,
        (_, Some(FileIcon::Doc)) => s::DOC,
        (_, Some(FileIcon::Music)) => s::MUSIC,
        _ => s::OTHER,
    }
}

pub fn papierkorb(voll: bool) -> Symbol {
    if voll { s::TRASH_VOLL } else { s::TRASH }
}

/// Seitenleiste in Explorer und „Speichern unter“: Kennung, Name, Symbol
pub const SEITENLEISTE: [(&str, &str, Symbol); 4] = [
    (root::DESKTOP, "Desktop", s::SEITE_DESKTOP),
    (root::DOKUMENTE, "Dokumente", s::SEITE_DOKUMENTE),
    (root::BILDER, "Bilder", s::SEITE_BILDER),
    (root::MUSIK, "Musik", s::SEITE_MUSIK),
];

pub fn programm_symbol(name: &str) -> Symbol {
    match name {
        "Explorer" => s::EXPLORER,
        "Editor" => s::EDITOR,
        _ => s::FOTOS,
    }
}
