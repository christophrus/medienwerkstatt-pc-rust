//! Zentraler Zustand, virtuelles Dateisystem und Ereignisbus.
//! Alle Änderungen laufen über die Aktionen unten. Der Desktop ruft sie auf, der Tutor hört mit.
//!
//! Der Zustand gehört dem Thread (Oberfläche: genau einer; Tests: jeder seinen eigenen).
//! Hörer werden erst aufgerufen, wenn der Zustand wieder frei ist. Sie dürfen also selbst Aktionen auslösen.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::sortierung;
use crate::typen::EreignisTyp as E;
use crate::typen::*;

pub type Knoten = IndexMap<String, FsNode>;

// ---------- Grundgerüst ----------

type Beobachter = Rc<dyn Fn()>;
type Hoerer = Rc<dyn Fn(&Ereignis)>;

thread_local! {
    static ZAEHLER: Cell<u32> = const { Cell::new(0) };
    static ZUSTAND: RefCell<State> = RefCell::new(anfangszustand());
    static BEOBACHTER: RefCell<Vec<(u32, Beobachter)>> = const { RefCell::new(Vec::new()) };
    static HOERER: RefCell<Vec<(u32, Hoerer)>> = const { RefCell::new(Vec::new()) };
    static NUMMER: Cell<u32> = const { Cell::new(0) };
}

fn hochzaehlen(z: &'static std::thread::LocalKey<Cell<u32>>) -> u32 {
    z.with(|c| {
        c.set(c.get() + 1);
        c.get()
    })
}

fn new_id() -> String {
    format!("n{}", hochzaehlen(&ZAEHLER))
}

fn root_nodes() -> Knoten {
    root::ALLE
        .iter()
        .map(|(id, name)| {
            let n = FsNode {
                id: id.to_string(),
                name: name.to_string(),
                typ: NodeType::Folder,
                parent_id: None,
                icon: None,
                deleted_from: None,
                inhalt: None,
                urname: None,
                herkunft: None,
            };
            (n.id.clone(), n)
        })
        .collect()
}

fn anfangszustand() -> State {
    State {
        nodes: root_nodes(),
        clipboard: None,
        explorer: ExplorerZustand { open: false, location: root::DOKUMENTE.into() },
        fenster: IndexMap::new(),
        fenster_stapel: vec![],
        startmenue: false,
        renaming_id: None,
        freigeschaltet: vec![],
        editor: EditorZustand::default(),
        speichern: None,
        rueckfrage: None,
        verworfen: false,
        neu_id: None,
        selected_ids: vec![],
        zug_daneben: false,
        settings: Settings { doppelklick_ms: 600, beschriftungen: true },
    }
}

/// Zustand lesen. In `f` keine Aktionen aufrufen.
pub fn mit<T>(f: impl FnOnce(&State) -> T) -> T {
    ZUSTAND.with_borrow(f)
}

/// Zustand ändern und danach alle Beobachter benachrichtigen.
fn aendere<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let r = ZUSTAND.with_borrow_mut(f);
    let alle = BEOBACHTER.with_borrow(|b| b.clone());
    alle.iter().for_each(|(_, f)| f());
    r
}

/// Meldet jede Zustandsänderung. Liefert eine Nummer für [`abmelden`].
pub fn beobachte(f: impl Fn() + 'static) -> u32 {
    let nr = hochzaehlen(&NUMMER);
    BEOBACHTER.with_borrow_mut(|b| b.push((nr, Rc::new(f))));
    nr
}

/// Meldet jedes Ereignis. Liefert eine Nummer für [`abmelden`].
pub fn on_event(f: impl Fn(&Ereignis) + 'static) -> u32 {
    let nr = hochzaehlen(&NUMMER);
    HOERER.with_borrow_mut(|h| h.push((nr, Rc::new(f))));
    nr
}

pub fn abmelden(nr: u32) {
    BEOBACHTER.with_borrow_mut(|b| b.retain(|(n, _)| *n != nr));
    HOERER.with_borrow_mut(|h| h.retain(|(n, _)| *n != nr));
}

/// Ereignis melden. Wird NACH der Zustandsänderung aufgerufen.
pub fn emit(e: Ereignis) {
    let alle = HOERER.with_borrow(|h| h.clone());
    alle.iter().for_each(|(_, f)| f(&e));
}

fn melde(typ: E) {
    emit(Ereignis::neu(typ));
}

fn melde_name(typ: E, name: &str) {
    emit(Ereignis::mit_name(typ, name));
}

// ---------- Hilfsfunktionen ----------

fn klein(s: &str) -> String {
    s.to_lowercase()
}

pub fn icon_for(name: &str) -> FileIcon {
    match klein(name.rsplit('.').next().unwrap_or("")).as_str() {
        "jpg" | "jpeg" | "png" | "gif" => FileIcon::Image,
        "txt" => FileIcon::Text,
        "doc" | "docx" | "odt" | "pdf" => FileIcon::Doc,
        "mp3" | "wav" | "ogg" => FileIcon::Music,
        _ => FileIcon::Other,
    }
}

impl State {
    pub fn node(&self, id: &str) -> Option<&FsNode> {
        self.nodes.get(id)
    }

    /// Kinder eines Ordners, Ordner zuerst, dann alphabetisch.
    pub fn children_of(&self, parent: &str) -> Vec<&FsNode> {
        let mut l: Vec<_> = self.nodes.values().filter(|n| n.liegt_in(parent)).collect();
        l.sort_by(|a, b| b.ist_ordner().cmp(&a.ist_ordner()).then_with(|| sortierung::vergleiche(&a.name, &b.name)));
        l
    }

    pub fn path_of(&self, id: &str) -> String {
        path_of(id, &self.nodes)
    }

    pub fn find_by_path(&self, path: &str) -> Option<&FsNode> {
        find_by_path(path, &self.nodes)
    }

    /// Findet eine Datei nach ihrem Namen beim Start der Lektion, auch wenn sie inzwischen anders heißt.
    pub fn von_ursprung(&self, urname: &str) -> Option<&FsNode> {
        self.nodes.values().find(|n| n.urname.as_ref().unwrap_or(&n.name) == urname)
    }

    pub fn programm_ist_offen(&self, name: &str) -> bool {
        self.fenster.contains_key(name)
    }

    pub fn ist_minimiert(&self, name: &str) -> bool {
        self.fenster.get(name).is_some_and(|f| f.minimiert)
    }

    /// Name des aktiven Fensters (oberstes, nicht minimiertes)
    pub fn aktives_fenster(&self) -> Option<&str> {
        self.fenster_stapel.iter().rev().find(|n| self.fenster.get(*n).is_some_and(|f| !f.minimiert)).map(String::as_str)
    }

    /// Gibt es im Editor Änderungen, die noch nicht gespeichert sind?
    pub fn editor_geaendert(&self) -> bool {
        self.editor.text != self.editor.gespeichert
    }

    /// Datei, die im Editor offen ist
    pub fn editor_datei(&self) -> Option<&FsNode> {
        self.editor.datei_id.as_ref().and_then(|id| self.nodes.get(id))
    }

    /// Der Editor meldet `text` erst, wenn man mit Enter (oder durch Speichern) „fertig“ sagt und seit dem letzten
    /// Speichern genug neue Wörter dastehen. Sonst ginge es mitten im Wort weiter.
    pub fn text_fertig(&self) -> bool {
        let alt: HashSet<_> = woerter(&self.editor.gespeichert).collect();
        woerter(&self.editor.text).filter(|w| !alt.contains(w)).count() >= EDITOR_WOERTER_MIN
    }

    /// Darf man diese Elemente hier ablegen? Nicht im selben Ordner und nicht in sich selbst.
    pub fn kann_ablegen(&self, ids: &[String], ziel: &str) -> bool {
        self.nodes.contains_key(ziel)
            && !ids.iter().any(|id| is_inside(ziel, id, &self.nodes))
            && ids.iter().any(|id| !self.nodes.get(id).is_some_and(|n| n.liegt_in(ziel)))
    }

    fn ohne_fenster(&mut self, name: &str) {
        self.fenster.shift_remove(name);
        self.fenster_stapel.retain(|n| n != name);
    }

    fn nach_oben(&mut self, name: &str) {
        self.fenster_stapel.retain(|n| n != name);
        self.fenster_stapel.push(name.into());
    }
}

pub const EDITOR_WOERTER_MIN: usize = 2;

fn woerter(t: &str) -> impl Iterator<Item = &str> {
    t.split_whitespace().filter(|w| w.encode_utf16().count() >= 2)
}

fn path_of(id: &str, nodes: &Knoten) -> String {
    match nodes.get(id) {
        None => String::new(),
        Some(n) => match &n.parent_id {
            None => n.name.clone(),
            Some(p) => format!("{}/{}", path_of(p, nodes), n.name),
        },
    }
}

fn find_by_path<'a>(path: &str, nodes: &'a Knoten) -> Option<&'a FsNode> {
    let mut teile = path.split('/').filter(|t| !t.is_empty());
    let erster = teile.next()?;
    let mut cur = nodes.values().find(|n| n.parent_id.is_none() && n.name == erster)?;
    for teil in teile {
        let kinder = || nodes.values().filter(|n| n.liegt_in(&cur.id));
        // Groß und klein ist egal, wie in Windows
        cur = kinder().find(|n| n.name == teil).or_else(|| kinder().find(|n| klein(&n.name) == klein(teil)))?;
    }
    Some(cur)
}

fn is_inside(id: &str, ancestor: &str, nodes: &Knoten) -> bool {
    let mut cur = Some(id);
    while let Some(c) = cur {
        if c == ancestor {
            return true;
        }
        cur = nodes.get(c).and_then(|n| n.parent_id.as_deref());
    }
    false
}

/// Zerlegt in Name und Endung (mit Punkt). Ein Punkt ganz vorn zählt nicht.
fn teile_endung(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    }
}

fn unique_name<'a>(parent: impl Into<Option<&'a str>>, wanted: &str, nodes: &Knoten, except: Option<&str>) -> String {
    let parent = parent.into();
    let taken: HashSet<String> =
        nodes.values().filter(|n| n.parent_id.as_deref() == parent && Some(n.id.as_str()) != except).map(|n| klein(&n.name)).collect();
    if !taken.contains(&klein(wanted)) {
        return wanted.into();
    }
    let (base, ext) = teile_endung(wanted);
    (2..).map(|i| format!("{base} ({i}){ext}")).find(|c| !taken.contains(&klein(c))).unwrap()
}

fn make_node(name: &str, typ: NodeType, parent: &str) -> FsNode {
    FsNode {
        id: new_id(),
        name: name.into(),
        typ,
        parent_id: Some(parent.into()),
        icon: (typ == NodeType::File).then(|| icon_for(name)),
        deleted_from: None,
        inhalt: None,
        urname: None,
        herkunft: None,
    }
}

fn dazu(nodes: &mut Knoten, n: FsNode) {
    nodes.insert(n.id.clone(), n);
}

const INVALID: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

// ---------- Explorer ----------

pub fn navigate(folder: &str) {
    let neu = aendere(|s| {
        let neu = !s.explorer.open;
        s.explorer = ExplorerZustand { open: true, location: folder.into() };
        s.selected_ids.clear();
        s.renaming_id = None;
        neu
    });
    if neu {
        oeffne_fenster("Explorer");
    }
    emit(Ereignis::neu(E::Navigiert).ort(mit(|s| s.path_of(folder))));
}

pub fn navigate_up() {
    if let Some(p) = mit(|s| s.node(&s.explorer.location).and_then(|n| n.parent_id.clone())) {
        navigate(&p);
    }
}

pub fn open_explorer(folder: Option<&str>) {
    let ort = folder.map(String::from).unwrap_or_else(|| mit(|s| s.explorer.location.clone()));
    aendere(|s| s.explorer = ExplorerZustand { open: true, location: ort.clone() });
    oeffne_fenster("Explorer");
    melde(E::ExplorerGeoeffnet);
    emit(Ereignis::neu(E::Navigiert).ort(mit(|s| s.path_of(&ort))));
}

pub fn close_explorer() {
    let war = aendere(|s| {
        s.selected_ids.clear();
        s.renaming_id = None;
        s.ohne_fenster("Explorer");
        std::mem::replace(&mut s.explorer.open, false)
    });
    melde(E::ExplorerGeschlossen);
    if war {
        melde_name(E::ProgrammGeschlossen, "Explorer");
    }
}

pub fn select(id: Option<&str>) {
    select_many(id.map(String::from).into_iter().collect());
}

pub fn select_many(ids: Vec<String>) {
    aendere(|s| s.selected_ids = ids);
}

pub fn zug_daneben(ja: bool) {
    if mit(|s| s.zug_daneben) != ja {
        aendere(|s| s.zug_daneben = ja);
    }
}

/// Zieht Elemente mit der Maus in einen anderen Ordner (wie in Windows: verschieben, nicht kopieren).
pub fn verschiebe(ids: &[String], ziel: &str) {
    if !mit(|s| s.kann_ablegen(ids, ziel)) {
        return;
    }
    if ziel == root::TRASH {
        remove(ids);
        return;
    }
    let (namen, ordner) = aendere(|s| {
        let mut namen = vec![];
        for id in ids {
            let Some(n) = s.nodes.get(id) else { continue };
            if n.parent_id.is_none() || n.liegt_in(ziel) {
                continue;
            }
            let name = unique_name(ziel, &n.name, &s.nodes, None);
            let n = &mut s.nodes[id];
            n.parent_id = Some(ziel.into());
            n.name = name.clone();
            namen.push(name);
        }
        s.selected_ids.clear();
        s.zug_daneben = false;
        (namen, s.nodes[ziel].name.clone())
    });
    for name in namen {
        emit(Ereignis::mit_name(E::Verschoben, name).ziel(&ordner));
    }
}

/// Legt „Neuer Ordner“ an und startet sofort das Umbenennen (wie in Windows).
pub fn create_folder(parent: &str) {
    let name = aendere(|s| {
        let name = unique_name(parent, "Neuer Ordner", &s.nodes, None);
        let n = make_node(&name, NodeType::Folder, parent);
        s.renaming_id = Some(n.id.clone());
        s.selected_ids = vec![n.id.clone()];
        s.neu_id = Some(n.id.clone());
        dazu(&mut s.nodes, n);
        name
    });
    melde_name(E::OrdnerErstellt, &name);
}

pub fn create_text_file(parent: &str) {
    aendere(|s| {
        let name = unique_name(parent, "Neues Textdokument.txt", &s.nodes, None);
        let n = make_node(&name, NodeType::File, parent);
        s.renaming_id = Some(n.id.clone());
        s.selected_ids = vec![n.id.clone()];
        dazu(&mut s.nodes, n);
    });
}

pub fn start_rename(id: &str) {
    aendere(|s| {
        s.renaming_id = Some(id.into());
        s.selected_ids = vec![id.into()];
    });
}

pub fn cancel_rename() {
    aendere(|s| s.renaming_id = None);
}

/// Benennt um. Leerer Name (oder nur noch die Endung) → bleibt, wie er war. Ungültige Zeichen werden entfernt.
/// Fehlt bei einer Datei die Endung (z. B. weil alles neu getippt wurde), bleibt die alte.
pub fn rename(id: &str, wanted: &str) {
    let ohne = wanted.replace(INVALID, "");
    let mut neu = ohne.trim().trim_end_matches(['.', ' ']).to_string();
    let umbenannt = aendere(|s| {
        s.renaming_id = None;
        let node = s.nodes.get(id)?;
        let endung = if node.ist_ordner() { "" } else { teile_endung(&node.name).1 };
        if !endung.is_empty() {
            if neu.starts_with('.') && !neu[1..].contains('.') {
                neu.clear();
            }
            if !neu.is_empty() && !neu.contains('.') {
                neu.push_str(endung);
            }
        }
        if neu.is_empty() || neu == node.name {
            return None;
        }
        let name = unique_name(node.parent_id.as_deref(), &neu, &s.nodes, Some(id));
        let node = &mut s.nodes[id];
        let alt = std::mem::replace(&mut node.name, name.clone());
        node.urname.get_or_insert_with(|| alt.clone());
        if !node.ist_ordner() {
            node.icon = Some(icon_for(&name));
        }
        Some((alt, name))
    });
    if let Some((alt, name)) = umbenannt {
        emit(Ereignis::mit_name(E::Umbenannt, name).alt(alt));
    }
}

fn in_ablage(wahl: &[String], mode: AblageArt, typ: E) {
    let (ids, namen): (Vec<_>, Vec<_>) =
        mit(|s| wahl.iter().filter_map(|id| s.node(id).map(|n| (id.clone(), n.name.clone()))).unzip());
    if ids.is_empty() {
        return;
    }
    aendere(|s| s.clipboard = Some(Clipboard { mode, ids }));
    namen.iter().for_each(|n| melde_name(typ, n));
}

pub fn copy(ids: &[String]) {
    in_ablage(ids, AblageArt::Copy, E::Kopiert);
}

pub fn cut(ids: &[String]) {
    in_ablage(ids, AblageArt::Cut, E::Ausgeschnitten);
}

fn deep_copy(id: &str, parent: &str, nodes: &mut Knoten, name: Option<String>) {
    let mut kopie = nodes[id].clone();
    kopie.id = new_id();
    kopie.parent_id = Some(parent.into());
    if let Some(n) = name {
        kopie.name = n;
    }
    kopie.deleted_from = None;
    kopie.urname = None;
    kopie.herkunft = None;
    let neu = kopie.id.clone();
    dazu(nodes, kopie);
    let kinder: Vec<_> = nodes.values().filter(|n| n.liegt_in(id)).map(|n| n.id.clone()).collect();
    for k in kinder {
        deep_copy(&k, &neu, nodes, None);
    }
}

fn copy_name(name: &str) -> String {
    let (base, ext) = teile_endung(name);
    format!("{base} - Kopie{ext}")
}

/// Fügt den Inhalt der Zwischenablage in einen Ordner ein. `false`, wenn nichts ging.
pub fn paste(target: &str) -> bool {
    let Some(cb) = mit(|s| s.clipboard.clone()) else { return false };
    if target == root::TRASH {
        return false;
    }
    let mut nodes = mit(|s| s.nodes.clone());
    let mut last = None;
    for id in &cb.ids {
        let Some(src) = nodes.get(id).cloned() else { continue };
        if mit(|s| is_inside(target, id, &s.nodes)) {
            continue; // nicht in sich selbst einfügen
        }
        if cb.mode == AblageArt::Copy {
            let belegt = nodes.values().any(|n| n.liegt_in(target) && klein(&n.name) == klein(&src.name));
            let name = if belegt { unique_name(target, &copy_name(&src.name), &nodes, None) } else { src.name };
            deep_copy(id, target, &mut nodes, Some(name.clone()));
            last = Some(name);
        } else {
            let name = if src.liegt_in(target) { src.name } else { unique_name(target, &src.name, &nodes, None) };
            let n = &mut nodes[id];
            n.parent_id = Some(target.into());
            n.name = name.clone();
            last = Some(name);
        }
    }
    let Some(last) = last else { return false };
    aendere(|s| {
        s.nodes = nodes;
        if cb.mode == AblageArt::Cut {
            s.clipboard = None;
        }
    });
    melde_name(E::Eingefuegt, &last);
    true
}

/// Verschiebt in den Papierkorb (ohne Rückfrage, wie in Windows 11).
pub fn remove(ids: &[String]) {
    let mut nodes = mit(|s| s.nodes.clone());
    let mut namen = vec![];
    for id in ids {
        let Some(n) = nodes.get(id) else { continue };
        if n.parent_id.is_none() || n.liegt_in(root::TRASH) {
            continue;
        }
        let name = unique_name(root::TRASH, &n.name, &nodes, None);
        let n = &mut nodes[id];
        n.deleted_from = n.parent_id.replace(root::TRASH.into());
        namen.push(std::mem::replace(&mut n.name, name));
    }
    if namen.is_empty() {
        return;
    }
    aendere(|s| {
        s.nodes = nodes;
        s.selected_ids.clear();
        s.zug_daneben = false;
    });
    namen.iter().for_each(|n| melde_name(E::Geloescht, n));
}

pub fn restore(ids: &[String]) {
    let mut nodes = mit(|s| s.nodes.clone());
    let mut namen = vec![];
    for id in ids {
        let Some(n) = nodes.get(id) else { continue };
        if !n.liegt_in(root::TRASH) {
            continue;
        }
        // Liegt der alte Ordner inzwischen im wiederhergestellten Element selbst, entstünde ein Kreis.
        let geht = |d: &String| nodes.contains_key(d) && !is_inside(d, id, &nodes);
        let ziel = n.deleted_from.clone().filter(geht).unwrap_or_else(|| root::DOKUMENTE.into());
        let name = unique_name(ziel.as_str(), &n.name, &nodes, None);
        let n = &mut nodes[id];
        n.deleted_from = None;
        n.parent_id = Some(ziel);
        n.name = name.clone();
        namen.push(name);
    }
    if namen.is_empty() {
        return;
    }
    aendere(|s| {
        s.nodes = nodes;
        s.selected_ids.clear();
    });
    namen.iter().for_each(|n| melde_name(E::Wiederhergestellt, n));
}

/// Endgültig löschen (nur im Papierkorb).
pub fn purge(id: &str) {
    fn weg(id: &str, nodes: &mut Knoten) {
        let kinder: Vec<_> = nodes.values().filter(|n| n.liegt_in(id)).map(|n| n.id.clone()).collect();
        kinder.iter().for_each(|k| weg(k, nodes));
        nodes.shift_remove(id);
    }
    aendere(|s| {
        weg(id, &mut s.nodes);
        s.selected_ids.clear();
    });
}

/// Datei/Ordner öffnen (Doppelklick). Ordner → hineinnavigieren, Textdatei mit Inhalt → Editor.
pub fn open(id: &str) {
    let Some(n) = mit(|s| s.node(id).cloned()) else { return };
    if n.ist_ordner() {
        navigate(id);
    } else if n.inhalt.is_some() {
        oeffne_im_editor(id);
    } else {
        melde_name(E::Geoeffnet, &n.name);
    }
}

pub fn set_doppelklick_ms(ms: u32) {
    aendere(|s| s.settings.doppelklick_ms = ms);
}

// ---------- Lektion vorbereiten ----------

/// Baut das Dateisystem für eine Lektion neu auf (Reset).
pub fn load_lesson(start: &Start) {
    let mut nodes = root_nodes();
    for pfad in &start.pfade {
        let typ = if pfad.ends_with('/') { NodeType::Folder } else { NodeType::File };
        let teile: Vec<_> = pfad.split('/').filter(|t| !t.is_empty()).collect();
        let fach = nodes.values().find(|n| n.parent_id.is_none() && n.name == teile[0]);
        let mut parent = fach.unwrap_or_else(|| panic!("unbekanntes Fach in „{pfad}“")).id.clone();
        for (i, teil) in teile.iter().enumerate().skip(1) {
            let da = nodes.values().find(|n| n.liegt_in(&parent) && n.name == *teil).map(|n| n.id.clone());
            parent = da.unwrap_or_else(|| {
                let t = if i == teile.len() - 1 { typ } else { NodeType::Folder };
                let n = make_node(teil, t, &parent);
                let id = n.id.clone();
                dazu(&mut nodes, n);
                id
            });
        }
    }
    for (pfad, inhalt) in &start.inhalte {
        if let Some(id) = find_by_path(pfad, &nodes).map(|n| n.id.clone()) {
            nodes[&id].inhalt = Some(inhalt.clone());
        }
    }
    for t in &start.papierkorb {
        let von = nodes.values().find(|n| n.parent_id.is_none() && n.name == t.herkunft);
        let von = von.map_or(root::DOKUMENTE.into(), |n| n.id.clone());
        let typ = if t.name.contains('.') { NodeType::File } else { NodeType::Folder };
        let mut n = make_node(&t.name, typ, root::TRASH);
        n.deleted_from = Some(von);
        dazu(&mut nodes, n);
    }
    let pfade: Vec<_> = nodes
        .values()
        .filter(|n| n.parent_id.is_some() && !n.liegt_in(root::TRASH))
        .map(|n| (n.id.clone(), path_of(&n.id, &nodes)))
        .collect();
    for (id, pfad) in pfade {
        nodes[&id].herkunft = Some(pfad);
    }
    let ort = find_by_path(&start.ort, &nodes).map_or(root::DOKUMENTE.into(), |n| n.id.clone());
    aendere(|s| {
        *s = State {
            nodes,
            explorer: ExplorerZustand { open: start.explorer_offen, location: ort },
            freigeschaltet: start.freigeschaltet.clone(),
            settings: s.settings.clone(),
            ..anfangszustand()
        };
        if start.explorer_offen {
            s.fenster.insert("Explorer".into(), FensterZustand::default());
            s.fenster_stapel.push("Explorer".into());
        }
    });
}

/// Freies Üben ohne Lektion.
pub fn load_default_fs() {
    let pfade = [
        "Dokumente/Einkaufsliste.txt",
        "Dokumente/Brief an Oma.docx",
        "Bilder/Sommerfest.jpg",
        "Bilder/Hund.jpg",
        "Musik/Lieblingslied.mp3",
    ];
    load_lesson(&Start {
        ort: "Dokumente".into(),
        explorer_offen: true,
        pfade: pfade.map(String::from).to_vec(),
        inhalte: [("Dokumente/Einkaufsliste.txt".to_string(), "Brot\nMilch\nÄpfel\n".to_string())].into(),
        freigeschaltet: vec![Funktion::SpeicherRueckfrage],
        papierkorb: vec![],
    });
}

// ---------- Programme / Fenster / Startmenü ----------

/// Öffnet ein Fenster bzw. holt es nach vorn (minimiert → wiederherstellen) und meldet, was davon geschah.
fn oeffne_fenster(name: &str) {
    let (offen, minimiert, aktiv) =
        mit(|s| (s.programm_ist_offen(name), s.ist_minimiert(name), s.aktives_fenster() == Some(name)));
    if !offen {
        aendere(|s| {
            s.fenster.insert(name.into(), FensterZustand::default());
            s.fenster_stapel.push(name.into());
        });
        melde_name(E::ProgrammGeoeffnet, name);
    } else if minimiert {
        aendere(|s| {
            s.fenster[name].minimiert = false;
            s.nach_oben(name);
        });
        melde_name(E::FensterWiederhergestellt, name);
        melde_name(E::FensterAktiviert, name);
    } else if !aktiv {
        aendere(|s| s.nach_oben(name));
        melde_name(E::FensterAktiviert, name);
    }
}

/// Programm öffnen (Startmenü, Desktop-Symbol). Ist es schon offen, kommt es nach vorn.
pub fn open_program(name: &str) {
    if name == "Explorer" {
        open_explorer(None);
    } else {
        oeffne_fenster(name);
    }
}

pub fn close_program(name: &str) {
    if name == "Explorer" {
        close_explorer();
    } else if !mit(|s| s.programm_ist_offen(name)) {
    } else if name == "Editor" {
        if !frage_nach(Danach::Schliessen) {
            schliesse_editor();
        }
    } else {
        aendere(|s| s.ohne_fenster(name));
        melde_name(E::ProgrammGeschlossen, name);
    }
}

pub fn minimize_window(name: &str) {
    if mit(|s| s.fenster.get(name).is_none_or(|f| f.minimiert)) {
        return;
    }
    aendere(|s| s.fenster[name].minimiert = true);
    melde_name(E::FensterMinimiert, name);
}

/// Maximieren bzw. wieder auf Normalgröße.
pub fn toggle_maximize(name: &str) {
    if !mit(|s| s.programm_ist_offen(name)) {
        return;
    }
    let max = aendere(|s| {
        s.nach_oben(name);
        let f = &mut s.fenster[name];
        f.maximiert = !f.maximiert;
        f.maximiert
    });
    melde_name(if max { E::FensterMaximiert } else { E::FensterWiederhergestellt }, name);
}

/// Fenster nach vorn (Klick ins Fenster). Meldet nur, wenn sich etwas ändert.
pub fn activate_window(name: &str) {
    if mit(|s| s.fenster.get(name).is_none_or(|f| f.minimiert) || s.aktives_fenster() == Some(name)) {
        return;
    }
    aendere(|s| s.nach_oben(name));
    melde_name(E::FensterAktiviert, name);
}

/// Klick auf ein Taskleisten-Symbol wie in Windows.
pub fn taskbar_click(name: &str) {
    if !mit(|s| s.programm_ist_offen(name)) {
        open_program(name);
    } else if mit(|s| s.aktives_fenster() == Some(name)) {
        minimize_window(name);
    } else {
        oeffne_fenster(name);
    }
}

/// Position/Größe setzen (beim Ziehen). Meldet nichts; siehe [`window_moved`].
pub fn set_window_rect(name: &str, r: Rechteck) {
    if mit(|s| s.programm_ist_offen(name)) {
        aendere(|s| s.fenster[name].rect = Some(r));
    }
}

/// Ziehen beendet (nur bei spürbarer Bewegung aufrufen).
pub fn window_moved(name: &str) {
    melde_name(E::FensterVerschoben, name);
}

pub fn open_startmenue() {
    if !mit(|s| s.startmenue) {
        aendere(|s| s.startmenue = true);
        melde(E::StartmenueGeoeffnet);
    }
}

pub fn close_startmenue() {
    if mit(|s| s.startmenue) {
        aendere(|s| s.startmenue = false);
        melde(E::StartmenueGeschlossen);
    }
}

pub fn toggle_startmenue() {
    if mit(|s| s.startmenue) { close_startmenue() } else { open_startmenue() }
}

// ---------- Editor: Öffnen, Rückfrage ----------

/// Fragt „Änderungen speichern?“, wenn nötig, und gibt dann `true` zurück.
/// Solange keine Lektion die Rückfrage erklärt hat, fragt der Editor nicht.
fn frage_nach(danach: Danach) -> bool {
    if !mit(|s| s.editor_geaendert() && s.freigeschaltet.contains(&Funktion::SpeicherRueckfrage)) {
        return false;
    }
    aendere(|s| s.rueckfrage = Some(danach));
    melde(E::RueckfrageGeoeffnet);
    true
}

/// Wie in Windows: Ein geschlossener Editor fängt beim nächsten Öffnen leer an.
fn schliesse_editor() {
    aendere(|s| {
        s.ohne_fenster("Editor");
        s.editor = EditorZustand::default();
        s.speichern = None;
        s.rueckfrage = None;
    });
    melde_name(E::ProgrammGeschlossen, "Editor");
}

fn lade_in_editor(id: &str) {
    let Some(n) = mit(|s| s.node(id).cloned()) else { return };
    let text = n.inhalt.unwrap_or_default();
    aendere(|s| s.editor = EditorZustand { text: text.clone(), datei_id: Some(id.into()), gespeichert: text });
    oeffne_fenster("Editor");
    melde_name(E::Geoeffnet, &n.name);
}

/// Textdatei im Editor öffnen. Ist sie schon offen, kommt der Editor nur nach vorn.
fn oeffne_im_editor(id: &str) {
    let (offen, selbe, name) = mit(|s| {
        let selbe = s.editor.datei_id.as_deref() == Some(id);
        (s.programm_ist_offen("Editor"), selbe, s.nodes[id].name.clone())
    });
    if offen && selbe {
        oeffne_fenster("Editor");
        melde_name(E::Geoeffnet, &name);
    } else if !offen || !frage_nach(Danach::Oeffnen { id: id.into() }) {
        lade_in_editor(id);
    }
}

fn mach_weiter(d: &Danach) {
    match d {
        Danach::Schliessen => schliesse_editor(),
        Danach::Oeffnen { id } => lade_in_editor(id),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Antwort {
    Speichern,
    NichtSpeichern,
    Abbrechen,
}

/// Antwort auf „Möchtest du die Änderungen speichern?“
pub fn beantworte_rueckfrage(antwort: Antwort) {
    let Some(d) = mit(|s| s.rueckfrage.clone()) else { return };
    aendere(|s| s.rueckfrage = None);
    match antwort {
        Antwort::Abbrechen => return,
        // erst „Speichern unter“, dann geht es weiter
        Antwort::Speichern if !speichere_editor(Some(d.clone())) => return,
        Antwort::Speichern => {}
        Antwort::NichtSpeichern => aendere(|s| s.verworfen = true),
    }
    mach_weiter(&d);
}

// ---------- Editor: Speichern ----------

pub fn set_editor_text(text: String) {
    aendere(|s| s.editor.text = text);
}

/// Öffnet „Speichern unter“. Wie Notepad beginnt es bei den Dokumenten.
pub fn oeffne_speichern_unter(danach: Option<Danach>) {
    aendere(|s| s.speichern = Some(SpeichernZustand { ort: root::DOKUMENTE.into(), danach }));
    melde(E::SpeichernDialogGeoeffnet);
}

pub fn speichern_ort(id: &str) {
    if !mit(|s| s.speichern.is_some() && s.node(id).is_some_and(FsNode::ist_ordner)) {
        return;
    }
    aendere(|s| {
        if let Some(sp) = &mut s.speichern {
            sp.ort = id.into();
        }
    });
    emit(Ereignis::neu(E::SpeichernOrt).ort(mit(|s| s.path_of(id))));
}

pub fn speichern_abbrechen() {
    if mit(|s| s.speichern.is_some()) {
        aendere(|s| s.speichern = None);
        melde(E::SpeichernAbgebrochen);
    }
}

/// Speichert den Editor-Text unter dem Namen im gewählten Ordner. Ohne Endung wird .txt angehängt.
pub fn speichere_unter(wunsch: &str) {
    let mut name = wunsch.trim().replace(INVALID, "");
    let Some(sp) = mit(|s| s.speichern.clone()) else { return };
    if name.is_empty() {
        return;
    }
    if !name.contains('.') {
        name.push_str(".txt");
    }
    let fertig = mit(State::text_fertig);
    let (name, text, ort) = aendere(|s| {
        let da = s.nodes.values().find(|n| n.liegt_in(&sp.ort) && !n.ist_ordner() && klein(&n.name) == klein(&name));
        let mut n = da.cloned().unwrap_or_else(|| make_node(&name, NodeType::File, &sp.ort));
        let text = s.editor.text.clone();
        n.inhalt = Some(text.clone());
        s.editor.datei_id = Some(n.id.clone());
        s.editor.gespeichert = text.clone();
        s.speichern = None;
        s.verworfen = false;
        let name = n.name.clone();
        dazu(&mut s.nodes, n);
        (name, text, s.path_of(&sp.ort))
    });
    if fertig {
        emit(Ereignis::text(text));
    }
    emit(Ereignis::mit_name(E::Gespeichert, name).ort(ort));
    if let Some(d) = &sp.danach {
        mach_weiter(d);
    }
}

/// „Speichern“: Hat der Text schon einen Platz, wird dorthin gespeichert (`true`),
/// sonst kommt „Speichern unter“ (`false`).
pub fn speichere_editor(danach: Option<Danach>) -> bool {
    if mit(|s| s.speichern.is_some() || s.rueckfrage.is_some()) {
        return false;
    }
    let platz = mit(|s| {
        let n = s.editor_datei()?;
        let p = n.parent_id.as_deref().filter(|p| *p != root::TRASH)?;
        Some((n.id.clone(), n.name.clone(), s.path_of(p)))
    });
    let Some((id, name, ort)) = platz else {
        oeffne_speichern_unter(danach);
        return false;
    };
    let fertig = mit(State::text_fertig);
    let text = aendere(|s| {
        s.verworfen = s.verworfen && !s.editor_geaendert();
        let text = s.editor.text.clone();
        s.nodes[&id].inhalt = Some(text.clone());
        s.editor.gespeichert = text.clone();
        text
    });
    if fertig {
        emit(Ereignis::text(text));
    }
    emit(Ereignis::mit_name(E::Gespeichert, name).ort(ort));
    true
}
