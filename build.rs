use std::{env, path::PathBuf};

const DISABLED: &str = "GET_CARGO_LOCK_DISABLED";
const ENABLED: &str = "GET_CARGO_LOCK_ENABLED";

fn main() {
    println!("cargo:rustc-check-cfg=cfg(get_cargo_lock_enabled)");

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let disabled = manifest_dir.join(DISABLED);
    let enabled = manifest_dir.join(ENABLED);
    println!("cargo:rerun-if-changed={}", disabled.display());
    println!("cargo:rerun-if-changed={}", enabled.display());

    if disabled.is_file() {
        return;
    }
    if !enabled.is_file() {
        panic!(
            "get-cargo-lock has neither its disabled nor enabled marker; reinstall the crate or rerun `cargo get-cargo-lock install <workspace>`"
        );
    }

    let lock = manifest_dir
        .ancestors()
        .map(|directory| directory.join("Cargo.lock"))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| {
            panic!(
                "get-cargo-lock could not find Cargo.lock above its injected proxy at {}",
                manifest_dir.display()
            )
        });

    println!("cargo:rerun-if-changed={}", lock.display());
    println!("cargo:rustc-cfg=get_cargo_lock_enabled");
    println!("cargo:rustc-env=GET_CARGO_LOCK_PATH={}", lock.display());
}
