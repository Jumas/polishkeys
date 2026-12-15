fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winres::WindowsResource::new();
    // Cross builds from Linux: mingw-w64 tools carry the target prefix.
    if cfg!(unix) {
        res.set_windres_path("x86_64-w64-mingw32-windres");
        res.set_ar_path("x86_64-w64-mingw32-ar");
    }
    // The tray icon and the autostart dialog load the icon by this id.
    res.set_icon_with_id("polishkeys.ico", "101");
    // TaskDialogIndirect resolves only with Common Controls v6.
    res.set_manifest(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
</assembly>"#,
    );
    res.set("CompanyName", "Jumas Labs");
    res.set("FileDescription", "polishkeys");
    res.set("ProductName", "polishkeys");
    res.set("InternalName", "polishkeys");
    res.set("OriginalFilename", "polishkeys.exe");
    res.set("LegalCopyright", "Copyright (C) Jumas Labs");
    let version = format!("{}.0", env!("CARGO_PKG_VERSION"));
    res.set("FileVersion", &version);
    res.set("ProductVersion", &version);
    res.compile().expect("failed to embed Windows resources");

    // winres links libresource.a, and GNU ld drops its unreferenced object,
    // so the exe would have no icon and no manifest.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR is set by cargo");
        println!("cargo:rustc-link-arg-bins={}/resource.o", out_dir);
    }
}
