use std::env;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(quickjs_turbo)");
    println!("cargo:rerun-if-env-changed=QUICKJS_TURBO");
    println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SDK_DIR");
    println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SOURCE_DIR");
    let enabled = cfg!(feature = "turbo")
        || env::var("QUICKJS_TURBO")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
            .unwrap_or(false)
        || env::var_os("QUICKJS_TURBO_SDK_DIR").is_some()
        || env::var_os("QUICKJS_TURBO_SOURCE_DIR").is_some();
    if enabled {
        println!("cargo:rustc-cfg=quickjs_turbo");
    }
}
