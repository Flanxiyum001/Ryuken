fn main() {
    println!("cargo:rerun-if-changed=resources/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("resources/icon.ico").set("ProductName", "Ryuken").set("FileDescription", "Ryuken");
        r.compile().expect("icon resource");
    }
}
