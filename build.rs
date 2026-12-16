// Embeds assets/icon.ico into the Windows executable. Never fails the build:
// without the Windows SDK resource compiler the exe simply gets no icon.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "WinRepairKit");
        res.set("FileDescription", "WinRepairKit - Windows repair toolkit");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the exe icon: {e}");
        }
    }
}
