//! Gives the programs an icon and puts the description of the winget
//! interface next to them, without which Windows cannot connect to winget.

use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

const INTERFACE: &str = "Microsoft.Management.Deployment.winmd";

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new("../..");
    let source = root.join("crates/yaumw-windows/metadata").join(INTERFACE);
    let icon = root.join("packaging/icon.ico");
    for file in [&source, &icon] {
        println!("cargo::rerun-if-changed={}", file.display());
    }
    // `OUT_DIR` is somewhere below the `build` folder of the profile.
    let output = env::var("OUT_DIR")?;
    let profile = Path::new(&output)
        .ancestors()
        .skip_while(|folder| !folder.ends_with("build"))
        .nth(1)
        .ok_or("unexpected target folder")?;
    fs::copy(&source, profile.join(INTERFACE))?;
    winresource::WindowsResource::new()
        .set_icon(icon.to_str().ok_or("invalid path")?)
        .set("ProductName", "YaUMW")
        .set("FileDescription", "YaUMW")
        .set("LegalCopyright", "© 2026 Sandro Schmidt")
        .compile()?;
    Ok(())
}
