//! Works out the name of this build for the title bar: the version, plus the commit when the build is not
//! of the release tag (see `src/build_version.rs`). `ROLL_MODEL_BUILD_LABEL` in the environment overrides it.

use std::process::Command;

#[path = "src/build_version.rs"]
mod build_version;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let label = match std::env::var("ROLL_MODEL_BUILD_LABEL") {
        Ok(label) if !label.trim().is_empty() => label.trim().to_string(),
        _ => {
            let hash = git(&["rev-parse", "--short=7", "HEAD"]).filter(|h| !h.is_empty());
            let tags = git(&["tag", "--points-at", "HEAD"]).unwrap_or_default();
            let dirty = git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty());
            build_version::label(&version, build_version::has_release_tag(&tags, &version), hash.as_deref(), dirty)
        }
    };
    println!("cargo:rustc-env=ROLL_MODEL_VERSION={label}");
    println!("cargo:rerun-if-env-changed=ROLL_MODEL_BUILD_LABEL");
    // A new commit or tag, or a change in the sources, can change the name.
    for path in [".git/HEAD", ".git/refs", ".git/packed-refs", "src", "core/src", "Cargo.toml"] {
        println!("cargo:rerun-if-changed={path}");
    }
}
