// Puts the icon into the Windows executable. `windows/icon.o` is prebuilt by
// tools/make_icon.py, so no resource compiler is needed to build the game.
fn main() {
    println!("cargo:rerun-if-changed=windows/icon.o");
    let target = |k: &str| std::env::var(k).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ARCH") == "x86_64" {
        let object = std::path::Path::new(&target("CARGO_MANIFEST_DIR")).join("windows/icon.o");
        println!("cargo:rustc-link-arg-bins={}", object.display());
    }
    // The page provides the browser's functions (web/page.html).
    if target("CARGO_CFG_TARGET_ARCH") == "wasm32" {
        println!("cargo:rustc-link-arg-bins=--allow-undefined");
    }
}
