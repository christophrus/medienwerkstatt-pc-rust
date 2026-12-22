fn main() {
    // `cargo werkzeug bauen` legt hier die Oberfläche ab. Der Ordner muss auch vorher schon da sein.
    std::fs::create_dir_all("../../dist").expect("Ordner dist lässt sich nicht anlegen");
    tauri_build::build();
}
