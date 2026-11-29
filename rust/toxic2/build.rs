use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-gnu") {
        return;
    }
    // Rust's self-contained GNU toolchain omits imm32; winapi already ships its import archive.
    let home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("USERPROFILE").unwrap_or_default()).join(".cargo")
        });
    if let Ok(registries) = fs::read_dir(home.join("registry").join("src")) {
        for registry in registries.flatten() {
            let library = registry
                .path()
                .join("winapi-x86_64-pc-windows-gnu-0.4.0")
                .join("lib")
                .join("libwinapi_imm32.a");
            if library.is_file() {
                let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
                fs::copy(&library, out.join("libimm32.a")).expect("Copy imm32 import library");
                // PE-mode LLD does not parse winapi's INPUT linker script.
                fs::copy(
                    library
                        .parent()
                        .unwrap()
                        .join("libwinapi_shcore-api-ms-win-shcore-scaling-l1-1-1.a"),
                    out.join("libwinapi_shcore.a"),
                )
                .expect("Copy shcore import library");
                println!("cargo:rustc-link-search=native={}", out.display());
                return;
            }
        }
    }
}
