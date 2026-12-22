//! Embeds the application icon in the Windows executable.

use std::{env, io};

const ICON: &str = "../../assets/icons/windows/lumenark.ico";

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={ICON}");

    // `cfg!(windows)` would describe the build machine, not the target.
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            .set("ProductName", "Lumenark")
            .set("FileDescription", "Lumenark")
            .compile()?;
    }
    Ok(())
}
