//! No Windows, grava o ícone e os dados de versão dentro do .exe.
fn main() {
    println!("cargo:rerun-if-changed=packaging/ilmarfy.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/ilmarfy.ico")
            .set("ProductName", "Ilmarfy")
            .set("FileDescription", "Ilmarfy");
        res.compile().expect("recursos do Windows");
    }
}
