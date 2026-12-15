// Packs the finished Rechnungswerk.exe into the setup program (compressed) and adds icon,
// version info and an "asInvoker" manifest (per-user install, no admin rights needed).
use std::path::PathBuf;

fn main() {
    let payload = std::env::var("RW_PAYLOAD").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("../target/portable/release/Rechnungswerk.exe"));
    println!("cargo:rerun-if-changed={}", payload.display());
    println!("cargo:rerun-if-env-changed=RW_PAYLOAD");
    let data = std::fs::read(&payload).unwrap_or_else(|e| panic!("Programmdatei fehlt ({}): {e} – bitte zuerst die Release-Version bauen", payload.display()));
    let packed = miniz_oxide::deflate::compress_to_vec(&data, 9);
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("payload.bin"), packed).unwrap();
    std::fs::write(out.join("payload_size.txt"), data.len().to_string()).unwrap();
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../assets/rechnungswerk.ico");
        r.set("ProductName", "Rechnungswerk");
        r.set("FileDescription", "Rechnungswerk 1.0.0 – Einrichtung");
        r.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
<dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
<dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
</windowsSettings></application>
</assembly>"#,
        );
        if let Err(e) = r.compile() {
            println!("cargo:warning=Symbol konnte nicht eingebettet werden: {e}");
        }
    }
}
