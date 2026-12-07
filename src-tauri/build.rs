fn main() {
    // Live tests (src/live_*.rs) read real databases and call real APIs, so they stay on the
    // developer's machine and are not in the repository. They compile only where they exist.
    println!("cargo::rustc-check-cfg=cfg(celah_live)");
    println!("cargo::rerun-if-changed=src/live_e2e.rs");
    if std::path::Path::new("src/live_e2e.rs").exists() {
        println!("cargo::rustc-cfg=celah_live");
    }
    tauri_build::build()
}
