// Puts the icon and the description into the Windows program.
use std::process::Command;
fn main() {
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-changed=data");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let out = std::env::var("OUT_DIR").unwrap();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let o = format!("{out}/app.{}", if msvc { "res" } else { "o" });
    let mut c = if msvc { let mut c = Command::new(rc()); c.args(["/nologo", "/fo", &o, "res/app.rc"]); c } else { let mut c = Command::new("x86_64-w64-mingw32-windres"); c.args(["res/app.rc", "-O", "coff", "-o", &o]); c };
    let ok = c.status().map_or(false, |s| s.success());
    if ok { println!("cargo:rustc-link-arg-bins={o}"); } else { println!("cargo:warning=no icon: the resource compiler (rc.exe or windres) did not work"); }
}
/// The newest rc.exe of the Windows SDK
fn rc() -> std::path::PathBuf {
    let kits = std::env::var("ProgramFiles(x86)").unwrap_or("C:/Program Files (x86)".into()) + "/Windows Kits/10/bin";
    let mut l: Vec<_> = std::fs::read_dir(kits).into_iter().flatten().flatten().map(|e| e.path().join("x64/rc.exe")).filter(|p| p.is_file()).collect();
    l.sort();
    l.pop().unwrap_or("rc.exe".into())
}
