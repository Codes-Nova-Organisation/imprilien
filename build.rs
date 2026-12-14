// Incorpore le manifeste Windows (compatibilité 7 → 11, DPI, contrôles communs v6)
// sans dépendance supplémentaire : l'éditeur de liens MSVC le fait lui-même.
fn main() {
    let dossier = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let manifeste = std::path::Path::new(&dossier)
        .join("ressources")
        .join("imprilien.manifest");
    println!("cargo:rerun-if-changed=ressources/imprilien.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifeste.display());
}
