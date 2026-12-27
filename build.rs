fn main() {
    println!("cargo:rustc-check-cfg=cfg(embed_loader)");
    println!("cargo:rerun-if-env-changed=COVERDOCK_LOADER");
    if std::env::var("COVERDOCK_LOADER").is_ok() {
        println!("cargo:rustc-cfg=embed_loader");
    }
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/day.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        winresource::WindowsResource::new().set_icon("assets/app.ico").set_icon_with_id("assets/day.ico", "2").set_manifest_file("assets/app.manifest").compile().expect("ressources Windows");
    }
}
