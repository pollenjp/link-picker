//! Windows の exe に manifest (PerMonitorV2 の DPI・Common Controls v6・UTF-8) を埋める。

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest::embed_manifest(embed_manifest::new_manifest("pollenjp.LinkPicker"))
            .expect("manifest を埋められない");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
