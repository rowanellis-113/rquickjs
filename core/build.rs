use std::env;

fn has_target_sdk_env() -> bool {
    if let Ok(target) = env::var("TARGET") {
        let u = target.replace('-', "_");
        let uu = u.to_ascii_uppercase();
        for key in [
            format!("QUICKJS_TURBO_SDK_DIR_{target}"),
            format!("QUICKJS_TURBO_SDK_DIR_{u}"),
            format!("QUICKJS_TURBO_SDK_DIR_{uu}"),
        ] {
            if env::var_os(&key).is_some() {
                return true;
            }
        }
    }
    false
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(quickjs_turbo)");
    println!("cargo:rerun-if-env-changed=QUICKJS_TURBO");
    println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SDK_DIR");
    println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SOURCE_DIR");
    if let Ok(target) = env::var("TARGET") {
        let u = target.replace('-', "_");
        println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SDK_DIR_{target}");
        println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SDK_DIR_{u}");
        println!("cargo:rerun-if-env-changed=QUICKJS_TURBO_SDK_DIR_{}", u.to_ascii_uppercase());
    }
    let enabled = cfg!(feature = "turbo")
        || env::var("QUICKJS_TURBO")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
            .unwrap_or(false)
        || env::var_os("QUICKJS_TURBO_SDK_DIR").is_some()
        || env::var_os("QUICKJS_TURBO_SOURCE_DIR").is_some()
        || has_target_sdk_env();
    if enabled {
        println!("cargo:rustc-cfg=quickjs_turbo");
    }
}
