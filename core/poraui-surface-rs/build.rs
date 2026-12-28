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

        let is_windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
        let (kind, filename) = if is_windows {
            ("dylib", "poraui_surface_ffi.lib")
        } else {
            ("static", "libporaui_surface_ffi.a")
        };
        let artifact = Path::new(&dir).join(filename);
        println!("cargo:rerun-if-changed={}", artifact.display());
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib={kind}=poraui_surface_ffi");
        println!("cargo:rustc-cfg=poraui_blood_surface_linked");
    }
}
