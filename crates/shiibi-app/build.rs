//! Sous Windows : icône et informations de version intégrées à shiibi.exe.
fn main() {
    println!("cargo:rerun-if-changed=../../packaging/shiibi.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../packaging/shiibi.ico");
        res.set("ProductName", "shiibi");
        res.set("FileDescription", "shiibi : mascottes de bureau chibi");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icône Windows non intégrée : {e}");
        }
    }
}
