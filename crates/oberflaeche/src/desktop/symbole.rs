//! Alle Symbole als Inline-SVG (keine externen Bilder, keine Symbol-Bibliothek).

use super::zeichnen::Symbol;

// ---------- Große, farbige Symbole ----------

pub const FOLDER: Symbol = Symbol::gross(
    r##"<path d="M4 11a3 3 0 0 1 3-3h10.5l4 4H41a3 3 0 0 1 3 3v22a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3z" fill="#E3A82B"/>
<path d="M4 19a3 3 0 0 1 3-3h34a3 3 0 0 1 3 3v18a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3z" fill="#FFCF4A"/>
<path d="M4 19a3 3 0 0 1 3-3h34a3 3 0 0 1 3 3v2H4z" fill="#FFDD7A"/>"##,
);

pub const EXPLORER: Symbol = Symbol::gross(
    r##"<path d="M4 10a3 3 0 0 1 3-3h10l4 4h20a3 3 0 0 1 3 3v22a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3z" fill="#E3A82B"/>
<path d="M4 18a3 3 0 0 1 3-3h34a3 3 0 0 1 3 3v19a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3z" fill="#FFCF4A"/>
<path d="M4 30h40v7a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3z" fill="#2F8FE6"/>
<path d="M4 30h40v2.5H4z" fill="#6DB6FF"/>"##,
);

pub const IMAGE: Symbol = Symbol::gross(
    r##"<rect x="5" y="8" width="38" height="32" rx="3.5" fill="#fff" stroke="#B9C2CC" stroke-width="1.5"/>
<rect x="8.5" y="11.5" width="31" height="25" rx="1.5" fill="#8CCBFF"/>
<circle cx="31.5" cy="18" r="3.4" fill="#FFD84D"/>
<path d="M8.5 36.5V30l9-8.5 8 8 5-4.5 9 7.5v4z" fill="#4CAF6A"/>
<path d="M8.5 36.5V33l9-7.5 8 7 5-3.5 9 5.5v2z" fill="#3B9457"/>"##,
);

pub const TEXT: Symbol = Symbol::gross(
    r##"<path d="M10 4h20l9 9v29a2.5 2.5 0 0 1-2.5 2.5h-26.5A2.5 2.5 0 0 1 8 42V6.5A2.5 2.5 0 0 1 10 4z" fill="#fff" stroke="#B9C2CC" stroke-width="1.5"/>
<path d="M30 4v7.5a1.5 1.5 0 0 0 1.5 1.5H39z" fill="#E3E8EE" stroke="#B9C2CC" stroke-width="1.5" stroke-linejoin="round"/>
<g stroke="#8A97A6" stroke-width="2" stroke-linecap="round">
<path d="M14 21h20M14 26h20M14 31h20M14 36h12"/>
</g>"##,
);

pub const DOC: Symbol = Symbol::gross(
    r##"<path d="M10 4h20l9 9v29a2.5 2.5 0 0 1-2.5 2.5h-26.5A2.5 2.5 0 0 1 8 42V6.5A2.5 2.5 0 0 1 10 4z" fill="#fff" stroke="#B9C2CC" stroke-width="1.5"/>
<path d="M30 4v7.5a1.5 1.5 0 0 0 1.5 1.5H39z" fill="#E3E8EE" stroke="#B9C2CC" stroke-width="1.5" stroke-linejoin="round"/>
<rect x="13" y="17" width="22" height="6" rx="1.5" fill="#2B7CD3"/>
<g stroke="#8A97A6" stroke-width="2" stroke-linecap="round">
<path d="M14 29h20M14 34h20M14 39h11"/>
</g>"##,
);

pub const MUSIC: Symbol = Symbol::gross(
    r##"<path d="M10 4h20l9 9v29a2.5 2.5 0 0 1-2.5 2.5h-26.5A2.5 2.5 0 0 1 8 42V6.5A2.5 2.5 0 0 1 10 4z" fill="#fff" stroke="#B9C2CC" stroke-width="1.5"/>
<path d="M30 4v7.5a1.5 1.5 0 0 0 1.5 1.5H39z" fill="#E3E8EE" stroke="#B9C2CC" stroke-width="1.5" stroke-linejoin="round"/>
<path d="M21 36.5V20.5l10-2.5v15" fill="none" stroke="#8E4FD0" stroke-width="2.4" stroke-linejoin="round" stroke-linecap="round"/>
<ellipse cx="18.5" cy="36.5" rx="3.6" ry="3" fill="#8E4FD0"/>
<ellipse cx="28.5" cy="33.5" rx="3.6" ry="3" fill="#8E4FD0"/>"##,
);

pub const OTHER: Symbol = Symbol::gross(
    r##"<path d="M10 4h20l9 9v29a2.5 2.5 0 0 1-2.5 2.5h-26.5A2.5 2.5 0 0 1 8 42V6.5A2.5 2.5 0 0 1 10 4z" fill="#fff" stroke="#B9C2CC" stroke-width="1.5"/>
<path d="M30 4v7.5a1.5 1.5 0 0 0 1.5 1.5H39z" fill="#E3E8EE" stroke="#B9C2CC" stroke-width="1.5" stroke-linejoin="round"/>
<path d="M17 24h14M17 30h14" stroke="#B9C2CC" stroke-width="2" stroke-linecap="round"/>"##,
);

pub const TRASH: Symbol = Symbol::gross(
    r##"<path d="M10 14h28l-2.4 26.2a3 3 0 0 1-3 2.8H15.4a3 3 0 0 1-3-2.8z" fill="#DDE6EF" stroke="#8FA1B5" stroke-width="1.6" stroke-linejoin="round"/>
<path d="M9 14h30" stroke="#8FA1B5" stroke-width="3" stroke-linecap="round"/>
<path d="M18 8.5h12" stroke="#8FA1B5" stroke-width="2.6" stroke-linecap="round"/>
<g stroke="#9DB0C5" stroke-width="2" stroke-linecap="round">
<path d="M18 20l.7 17M24 20v17M30 20l-.7 17"/>
</g>"##,
);

pub const START: Symbol = Symbol::gross(
    r##"<rect x="6" y="6" width="17" height="17" rx="2" fill="#2F8FE6"/>
<rect x="25" y="6" width="17" height="17" rx="2" fill="#2F8FE6"/>
<rect x="6" y="25" width="17" height="17" rx="2" fill="#2F8FE6"/>
<rect x="25" y="25" width="17" height="17" rx="2" fill="#2F8FE6"/>"##,
);

pub const EDITOR: Symbol = Symbol::gross(
    r##"<rect x="9" y="4" width="30" height="40" rx="4" fill="#4FA8F0"/>
<rect x="9" y="4" width="30" height="9" rx="4" fill="#2F7FD6"/>
<rect x="9" y="9" width="30" height="4" fill="#2F7FD6"/>
<rect x="14" y="19" width="20" height="2.6" rx="1.3" fill="#fff"/>
<rect x="14" y="25" width="20" height="2.6" rx="1.3" fill="#fff"/>
<rect x="14" y="31" width="13" height="2.6" rx="1.3" fill="#fff"/>
<path d="M30 40l12-12 3.5 3.5-12 12-5 1.5z" fill="#FFCF4A" stroke="#C48A12" stroke-width="1"/>"##,
);

pub const FOTOS: Symbol = Symbol::gross(
    r##"<rect x="4" y="8" width="40" height="32" rx="5" fill="#fff" stroke="#9AB8DA" stroke-width="1.5"/>
<rect x="7" y="11" width="34" height="26" rx="3" fill="#8CC8FF"/>
<circle cx="33" cy="19" r="4" fill="#FFD54A"/>
<path d="M7 37V30l9-9 8 8 5-4 12 10v2a3 3 0 0 1-3 3H10a3 3 0 0 1-3-3z" fill="#4FB26B"/>
<path d="M7 37v-3l9-8 8 7 5-3 12 7v1a3 3 0 0 1-3 3H10a3 3 0 0 1-3-3z" fill="#2F8F55"/>"##,
);

pub const TRASH_VOLL: Symbol = Symbol::gross(
    r##"<g>
<path d="M14 14l-2-7 10-2 2 8z" fill="#fff" stroke="#B9C2CC" stroke-width="1.3" stroke-linejoin="round"/>
<path d="M24 13l3-8 9 3-3 8z" fill="#F4F6F8" stroke="#B9C2CC" stroke-width="1.3" stroke-linejoin="round"/>
<path d="M17 13l2-6M28 11l2-4" stroke="#C5CDD6" stroke-width="1.3"/>
</g>
<path d="M10 14h28l-2.4 26.2a3 3 0 0 1-3 2.8H15.4a3 3 0 0 1-3-2.8z" fill="#DDE6EF" stroke="#8FA1B5" stroke-width="1.6" stroke-linejoin="round"/>
<path d="M9 14h30" stroke="#8FA1B5" stroke-width="3" stroke-linecap="round"/>
<path d="M18 8.5h12" stroke="#8FA1B5" stroke-width="2.6" stroke-linecap="round"/>
<g stroke="#9DB0C5" stroke-width="2" stroke-linecap="round">
<path d="M18 20l.7 17M24 20v17M30 20l-.7 17"/>
</g>"##,
);

// ---------- Graue, nur dekorative Kacheln im Startmenü ----------

pub const GRAU_EINSTELLUNGEN: Symbol = Symbol::gross(
    r##"<rect x="6" y="6" width="36" height="36" rx="8" fill="#C9D0D8"/>
<circle cx="24" cy="24" r="8" fill="none" stroke="#fff" stroke-width="4"/>
<circle cx="24" cy="24" r="2.5" fill="#fff"/>"##,
);

pub const GRAU_RECHNER: Symbol = Symbol::gross(
    r##"<rect x="6" y="6" width="36" height="36" rx="8" fill="#C9D0D8"/>
<rect x="13" y="12" width="22" height="7" rx="2" fill="#fff"/>
<rect x="13" y="23" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="21" y="23" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="29" y="23" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="13" y="30" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="21" y="30" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="29" y="30" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="13" y="37" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="21" y="37" width="6" height="5" rx="1.5" fill="#fff"/>
<rect x="29" y="37" width="6" height="5" rx="1.5" fill="#fff"/>"##,
);

pub const GRAU_KALENDER: Symbol = Symbol::gross(
    r##"<rect x="6" y="6" width="36" height="36" rx="8" fill="#C9D0D8"/>
<rect x="12" y="14" width="24" height="22" rx="3" fill="#fff"/>
<rect x="12" y="14" width="24" height="6" rx="3" fill="#aab3bd"/>
<rect x="17" y="25" width="5" height="4" fill="#C9D0D8"/>
<rect x="26" y="25" width="5" height="4" fill="#C9D0D8"/>"##,
);

pub const GRAU_WETTER: Symbol = Symbol::gross(
    r##"<rect x="6" y="6" width="36" height="36" rx="8" fill="#C9D0D8"/>
<circle cx="20" cy="21" r="6" fill="#fff"/>
<path d="M17 36a6 6 0 0 1 1-12 8 8 0 0 1 15 2 5 5 0 0 1 0 10z" fill="#fff" stroke="#C9D0D8" stroke-width="1.5"/>"##,
);

pub const GRAU_MAIL: Symbol = Symbol::gross(
    r##"<rect x="6" y="6" width="36" height="36" rx="8" fill="#C9D0D8"/>
<rect x="11" y="15" width="26" height="19" rx="3" fill="#fff"/>
<path d="M12 17l12 9 12-9" fill="none" stroke="#C9D0D8" stroke-width="2"/>"##,
);

// ---------- Kleine einfarbige Symbole (Menü, Leisten) ----------

pub const CUT: Symbol = Symbol::klein(
    r##"<circle cx="6" cy="6.5" r="2.7"/>
<circle cx="6" cy="17.5" r="2.7"/>
<path d="M8.2 8.2L20 19M8.2 15.8L20 5"/>"##,
);

pub const COPY: Symbol = Symbol::klein(
    r##"<rect x="8.5" y="8.5" width="11.5" height="12" rx="2"/>
<path d="M15.5 8.5V5.5a2 2 0 0 0-2-2h-8a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h3"/>"##,
);

pub const RENAME: Symbol = Symbol::klein(
    r##"<rect x="2.5" y="8" width="19" height="8.5" rx="2"/>
<path d="M8 4.5v15M6 4.5h4M6 19.5h4"/>"##,
);

pub const DELETE: Symbol = Symbol::klein(
    r##"<path d="M4 6.5h16M9.5 6.5V4h5v2.5M6.5 6.5l1 13a1.5 1.5 0 0 0 1.5 1.4h6a1.5 1.5 0 0 0 1.5-1.4l1-13M10 10.5v6.5M14 10.5v6.5"/>"##,
);

pub const PASTE: Symbol = Symbol::klein(
    r##"<rect x="4.5" y="4.5" width="15" height="17" rx="2"/>
<rect x="8.5" y="2.5" width="7" height="4" rx="1.2"/>"##,
);

pub const RESTORE: Symbol = Symbol::klein(
    r##"<path d="M4 12a8 8 0 1 0 2.6-5.9"/>
<path d="M4 4.5v4.6h4.6"/>"##,
);

pub const OPEN: Symbol = Symbol::klein(
    r##"<path d="M3.5 7a1.5 1.5 0 0 1 1.5-1.5h4l2 2h8a1.5 1.5 0 0 1 1.5 1.5v8.5A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z"/>"##,
);

pub const PLUS: Symbol = Symbol::klein(
    r##"<path d="M12 5v14M5 12h14"/>"##,
);

pub const BACK: Symbol = Symbol::klein(
    r##"<path d="M19 12H5M11 5.5L4.5 12 11 18.5"/>"##,
);

pub const FORWARD: Symbol = Symbol::klein(
    r##"<path d="M5 12h14M13 5.5l6.5 6.5-6.5 6.5"/>"##,
);

pub const UP: Symbol = Symbol::klein(
    r##"<path d="M12 19V5M5.5 11L12 4.5 18.5 11"/>"##,
);

pub const MINIMIZE: Symbol = Symbol::klein(
    r##"<path d="M5 12h14"/>"##,
);

pub const MAXIMIZE: Symbol = Symbol::klein(
    r##"<rect x="5.5" y="5.5" width="13" height="13" rx="2"/>"##,
);

pub const CLOSE: Symbol = Symbol::klein(
    r##"<path d="M5.5 5.5l13 13M18.5 5.5l-13 13"/>"##,
);

pub const INFO: Symbol = Symbol::klein(
    r##"<circle cx="12" cy="12" r="8.5"/>
<path d="M12 11v5M12 7.7v.2"/>"##,
);

pub const VIEW: Symbol = Symbol::klein(
    r##"<rect x="4" y="4" width="6.5" height="6.5" rx="1.2"/>
<rect x="13.5" y="4" width="6.5" height="6.5" rx="1.2"/>
<rect x="4" y="13.5" width="6.5" height="6.5" rx="1.2"/>
<rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.2"/>"##,
);

pub const SORT: Symbol = Symbol::klein(
    r##"<path d="M7 5v14M3.5 15.5L7 19l3.5-3.5M17 19V5M13.5 8.5L17 5l3.5 3.5"/>"##,
);

pub const REFRESH: Symbol = Symbol::klein(
    r##"<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3M19.5 4.5v4.2h-4.2"/>"##,
);

pub const POWER: Symbol = Symbol::klein(
    r##"<path d="M12 3.5v8"/>
<path d="M7 6.5a7.5 7.5 0 1 0 10 0"/>"##,
);

pub const SEARCH: Symbol = Symbol::klein(
    r##"<circle cx="10.5" cy="10.5" r="6"/>
<path d="M15 15l5 5"/>"##,
);

pub const CHEVRON_RIGHT: Symbol = Symbol::klein(
    r##"<path d="M9 5l7 7-7 7"/>"##,
);

pub const CHEVRON_LEFT: Symbol = Symbol::klein(
    r##"<path d="M14.5 5.5L8 12l6.5 6.5"/>"##,
);

pub const RESTORE_WIN: Symbol = Symbol::klein(
    r##"<rect x="4.5" y="8.5" width="11" height="11" rx="2"/>
<path d="M8.5 8.5V6.5a2 2 0 0 1 2-2h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-2"/>"##,
);

// ---------- Kleine farbige Symbole für die Seitenleiste ----------

pub const SEITE_DESKTOP: Symbol = Symbol::bunt(
    r##"<rect x="3" y="4.5" width="18" height="12.5" rx="2" fill="#4A9BEA"/>
<rect x="3" y="4.5" width="18" height="4" rx="2" fill="#7DBBFA"/>
<path d="M9 20h6M12 17v3" stroke="#6C7A89" stroke-width="1.7" stroke-linecap="round"/>"##,
);

pub const SEITE_DOKUMENTE: Symbol = Symbol::bunt(
    r##"<path d="M6 2.5h8.5L19 7v13a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 20V4A1.5 1.5 0 0 1 6 2.5z" fill="#fff" stroke="#8A97A6" stroke-width="1.3"/>
<path d="M8 11h8M8 14.5h8M8 18h5" stroke="#4A9BEA" stroke-width="1.5" stroke-linecap="round"/>"##,
);

pub const SEITE_BILDER: Symbol = Symbol::bunt(
    r##"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="#8CCBFF" stroke="#5FA6DE" stroke-width="1.2"/>
<circle cx="16.5" cy="9.5" r="1.8" fill="#FFD84D"/>
<path d="M3.6 18.5l5.4-6 4 4 2.5-2.2 5 4.2z" fill="#3B9457"/>"##,
);

pub const SEITE_MUSIK: Symbol = Symbol::bunt(
    r##"<path d="M9 17.5V6l9-2v11" fill="none" stroke="#E0527A" stroke-width="1.9" stroke-linejoin="round" stroke-linecap="round"/>
<ellipse cx="6.8" cy="17.5" rx="2.8" ry="2.3" fill="#E0527A"/>
<ellipse cx="15.8" cy="15.5" rx="2.8" ry="2.3" fill="#E0527A"/>"##,
);
