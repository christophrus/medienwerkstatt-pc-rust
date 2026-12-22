// Lädt die in Rust geschriebene Oberfläche (WebAssembly). Ohne JavaScript geht dieser eine Schritt nicht.
import init from './oberflaeche.js';

init({ module_or_path: 'oberflaeche_bg.wasm' });
