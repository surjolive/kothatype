//! Embed the app icon + version info into KothaType.exe (Windows).
//! Developer: SURJO LIVE | Publisher: SURJO LIVE (https://github.com/surjolive)

#[cfg(windows)]
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "KothaType");
    res.set(
        "FileDescription",
        "KothaType — Bangla/English/Hindi voice typing (Developer: SURJO LIVE, Publisher: SURJO LIVE)",
    );
    res.set("CompanyName", "SURJO LIVE");
    res.set("Publisher", "SURJO LIVE");
    res.set("LegalCopyright", "Copyright (c) SURJO LIVE");
    if let Err(e) = res.compile() {
        // Icon is polish; never fail the whole build for it.
        println!("cargo:warning=KothaType icon resource failed: {}", e);
    }
}

#[cfg(not(windows))]
fn main() {}
