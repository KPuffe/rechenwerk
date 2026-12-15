// Program icon and version information for the Windows .exe
fn main() {
    println!("cargo:rerun-if-changed=assets/rechnungswerk.ico");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/rechnungswerk.ico");
        r.set("ProductName", "Rechnungswerk");
        r.set("FileDescription", "Rechnungswerk – Rechnungen, Angebote, Kunden");
        r.set("LegalCopyright", "Rechnungswerk");
        if let Err(e) = r.compile() {
            println!("cargo:warning=Programmsymbol konnte nicht eingebettet werden: {e}");
        }
    }
}
