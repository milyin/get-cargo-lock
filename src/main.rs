use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use toml_edit::{value, Array, DocumentMut, Item, Table};

mod config;

const PACKAGE: &str = "get-cargo-lock";
const GENERATED_MARKER: &str = ".get-cargo-lock-generated";
const LIB_RS: &str = include_str!("lib.rs");
const CONFIG_RS: &str = include_str!("config.rs");
const BUILD_RS: &str = include_str!("../build.rs");

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() == Some("get-cargo-lock".as_ref()) {
        // Cargo passes the subcommand name to cargo-get-cargo-lock.
    } else {
        args = env::args_os().skip(1);
    }

    match args
        .next()
        .and_then(|arg| arg.into_string().ok())
        .as_deref()
    {
        Some("install") => {
            let target = args
                .next()
                .context("usage: cargo get-cargo-lock install <path>")?;
            if args.next().is_some() {
                bail!("usage: cargo get-cargo-lock install <path>");
            }
            install(Path::new(&target))
        }
        Some("--version" | "-V") => {
            println!("cargo-get-cargo-lock {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => bail!("usage: cargo get-cargo-lock install <path>"),
    }
}

fn install(target: &Path) -> Result<()> {
    let manifest = locate_manifest(target)?;
    let root = manifest
        .parent()
        .context("Cargo.toml has no parent directory")?;
    let manifest_text = fs::read_to_string(&manifest)
        .with_context(|| format!("failed to read {}", manifest.display()))?;
    let mut document = manifest_text
        .parse::<DocumentMut>()
        .with_context(|| format!("failed to parse {}", manifest.display()))?;
    let is_workspace = document.get("workspace").is_some();
    if !is_workspace && document.get("package").is_none() {
        bail!(
            "{} is neither a package nor a workspace manifest",
            manifest.display()
        );
    }

    let proxy = root.join(PACKAGE);
    validate_proxy(&proxy)?;
    configure_manifest(&mut document, root, &proxy, is_workspace)?;
    write_proxy(&proxy)?;
    fs::write(&manifest, document.to_string())
        .with_context(|| format!("failed to update {}", manifest.display()))?;

    println!("Installed the get-cargo-lock proxy in {}", proxy.display());
    println!(
        "Run `cargo check` in {} to update Cargo.lock.",
        root.display()
    );
    Ok(())
}

fn locate_manifest(target: &Path) -> Result<PathBuf> {
    let target = target
        .canonicalize()
        .with_context(|| format!("{} does not exist", target.display()))?;
    if target.is_file() {
        if target.file_name().and_then(|name| name.to_str()) != Some("Cargo.toml") {
            bail!("{} is not a Cargo.toml", target.display());
        }
        return Ok(target);
    }
    let manifest = target.join("Cargo.toml");
    if !manifest.is_file() {
        bail!("{} does not contain Cargo.toml", target.display());
    }
    Ok(manifest)
}

fn validate_proxy(proxy: &Path) -> Result<()> {
    if !proxy.exists() || proxy.join(GENERATED_MARKER).is_file() {
        return Ok(());
    }
    bail!(
        "refusing to overwrite unrecognized directory {}; remove or rename it first",
        proxy.display()
    )
}

fn configure_manifest(
    document: &mut DocumentMut,
    root: &Path,
    proxy: &Path,
    already_workspace: bool,
) -> Result<()> {
    if !already_workspace {
        let mut workspace = Table::new();
        let mut members = Array::new();
        members.push(".");
        workspace["members"] = value(members);
        document["workspace"] = Item::Table(workspace);
    }

    let members = document["workspace"]["members"]
        .or_insert(value(Array::new()))
        .as_array_mut()
        .context("workspace.members must be an array")?;
    if !members
        .iter()
        .any(|member| member.as_str() == Some(PACKAGE))
    {
        members.push(PACKAGE);
    }

    let relative = pathdiff::diff_paths(proxy, root).context("failed to compute proxy path")?;
    document["patch"]["crates-io"][PACKAGE]["path"] = value(relative.to_string_lossy().to_string());
    Ok(())
}

fn write_proxy(proxy: &Path) -> Result<()> {
    fs::create_dir_all(proxy.join("src"))
        .with_context(|| format!("failed to create {}", proxy.display()))?;
    fs::write(proxy.join("Cargo.toml"), proxy_manifest())?;
    fs::write(proxy.join("src/lib.rs"), LIB_RS)?;
    fs::write(proxy.join("src/config.rs"), CONFIG_RS)?;
    fs::write(proxy.join("build.rs"), BUILD_RS)?;
    fs::write(proxy.join(GENERATED_MARKER), env!("CARGO_PKG_VERSION"))?;

    let blocking_file = proxy.join(config::BLOCKING_FILE);
    fs::write(&blocking_file, b"")?;
    fs::remove_file(blocking_file)?;
    Ok(())
}

fn proxy_manifest() -> String {
    format!(
        "[package]\nname = \"{PACKAGE}\"\nversion = \"{}\"\nedition = \"2021\"\nrust-version = \"1.85\"\nlicense = \"MIT OR Apache-2.0\"\npublish = false\nbuild = \"build.rs\"\n\n[lib]\nname = \"get_cargo_lock\"\npath = \"src/lib.rs\"\n",
        env!("CARGO_PKG_VERSION")
    )
}
