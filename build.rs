//! Embute o ícone do Covil no executável Windows (recurso Win32).
//! Requer `windres` (mingw) no PATH ou na variável WINDRES; sem ele,
//! compila sem ícone em vez de quebrar a build.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=resource.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let windres = std::env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let res_obj = out_dir.join("resource.o");
    let status = Command::new(&windres)
        .args(["resource.rc", "-O", "coff", "-o"])
        .arg(&res_obj)
        .status();
    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg={}", res_obj.display());
        }
        _ => {
            println!("cargo:warning=windres não encontrado; compilando sem ícone embutido");
        }
    }
}
