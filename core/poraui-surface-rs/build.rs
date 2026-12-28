use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PORAUI_BLOOD_SURFACE_LIB_DIR");
    println!("cargo:rustc-check-cfg=cfg(poraui_blood_surface_linked)");

    if std::env::var_os("CARGO_FEATURE_BLOOD_FFI").is_some() {
        let dir = std::env::var("PORAUI_BLOOD_SURFACE_LIB_DIR")
            .ok()
            .filter(|v| !v.trim().is_empty());
        let Some(dir) = dir else {
            println!(
                "cargo:warning=poraui-surface-rs: feature `blood-ffi` enabled without \
                 PORAUI_BLOOD_SURFACE_LIB_DIR; live Blood FFI calls are stubbed until \
                 PORAUI_BLOOD_SURFACE_LIB_DIR is provided."
            );
            return;
        };

        let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
        let lib_dir = Path::new(&dir);
        let (kind, filename, add_rpath) = match target_os.as_str() {
            "windows" => ("dylib", "poraui_surface_ffi.lib", false),
            "macos" => {
                if lib_dir.join("libporaui_surface_ffi.dylib").exists() {
                    ("dylib", "libporaui_surface_ffi.dylib", true)
                } else {
                    ("static", "libporaui_surface_ffi.a", false)
                }
            }
            _ => {
                if lib_dir.join("libporaui_surface_ffi.so").exists() {
                    ("dylib", "libporaui_surface_ffi.so", true)
                } else {
                    ("static", "libporaui_surface_ffi.a", false)
                }
            }
        };
        let artifact = lib_dir.join(filename);
        if !artifact.exists() {
            println!(
                "cargo:warning=poraui-surface-rs: expected Blood surface library `{}` was not found in `{dir}`",
                artifact.display()
            );
        }
        println!("cargo:rerun-if-changed={}", artifact.display());
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib={kind}=poraui_surface_ffi");
        // Note: `-Wl,-rpath` applies to this crate's binaries/tests; downstream crates linking
        // a shared `.so`/`.dylib` should also set `LD_LIBRARY_PATH` / `DYLD_LIBRARY_PATH`.
        if add_rpath {
            println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}");
        }
        println!("cargo:rustc-cfg=poraui_blood_surface_linked");
    }
}
