fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        use embed_manifest::manifest::{ActiveCodePage, DpiAwareness};
        let manifest = embed_manifest::new_manifest("claude-nonstop.notch").dpi_awareness(DpiAwareness::PerMonitorV2).active_code_page(ActiveCodePage::Utf8);
        embed_manifest::embed_manifest(manifest).expect("the manifest goes into the program");
    }
}
