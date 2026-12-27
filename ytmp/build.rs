use std::process::Command;
fn main() {
    println!("cargo:rerun-if-changed=logo.ico");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let icon = std::fs::canonicalize("logo.ico").unwrap();
    let rc = out.join("app.rc");
    std::fs::write(
        &rc,
        format!(
            "1 ICON \"{}\"",
            icon.display()
                .to_string()
                .trim_start_matches(r"\\?\")
                .replace('\\', "/")
        ),
    )
    .unwrap();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let obj = out.join(if msvc { "icon.res" } else { "icon.o" });
    let status = if msvc {
        Command::new("rc.exe")
            .arg("/nologo")
            .arg("/fo")
            .arg(&obj)
            .arg(rc)
            .status()
    } else {
        Command::new("windres")
            .arg(rc)
            .args(["-O", "coff", "-o"])
            .arg(&obj)
            .status()
    };
    assert!(status
        .expect("Windows resource compiler required")
        .success());
    println!("cargo:rustc-link-arg={}", obj.display());
}
