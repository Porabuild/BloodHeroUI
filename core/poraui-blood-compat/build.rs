use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PORAUI_BLOOD_CORE_LIB_DIR");
    if std::env::var_os("CARGO_FEATURE_BLOOD_FFI").is_some() {
        let dir = std::env::var("PORAUI_BLOOD_CORE_LIB_DIR").expect(
            "PORAUI_BLOOD_CORE_LIB_DIR must point to the directory containing poraui_core_ffi.lib/.a/.so/.dylib",
        );
        let is_windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
        let (kind, filename) = if is_windows {
            ("dylib", "poraui_core_ffi.lib")
        } else {
            ("static", "libporaui_core_ffi.a")
        };
        let artifact = Path::new(&dir).join(filename);
        println!("cargo:rerun-if-changed={}", artifact.display());
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib={kind}=poraui_core_ffi");
    }
}
