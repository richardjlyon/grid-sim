//! Embeds the engine git hash at build time (ADR-5: every output
//! artefact carries the engine version). Build scripts may run commands;
//! this is not a library-crate wall-clock/environment read.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[path = "src/engine_version.rs"]
#[allow(dead_code)]
mod engine_version;

fn main() {
    let git_hash = git(&["rev-parse", "HEAD"]);
    let git_dirty =
        git(&["status", "--porcelain"]).is_none_or(|s| engine_version::tree_changed(&s));
    // A public copy has no Git history: its export writes the source
    // commit here instead (scripts/export-public-snapshot.sh).
    let version_file = std::fs::read_to_string("../ENGINE_VERSION").ok();
    let version = engine_version::resolve(git_hash.as_deref(), git_dirty, version_file.as_deref());
    if !version.citable {
        println!(
            "cargo:warning=this build's outputs cannot be cited: no Git and no ENGINE_VERSION \
             file (stamp unknown), or a tree with changes the commit does not hold (stamp -dirty)"
        );
    }
    println!("cargo:rustc-env=GRID_ENGINE_GIT_HASH={}", version.stamp);
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/index");
    println!("cargo:rerun-if-changed=../ENGINE_VERSION");
    // A change to the locked dependencies or to a reference file changes
    // what a result means, so it must change the stamp too.
    println!("cargo:rerun-if-changed=../Cargo.lock");
    println!("cargo:rerun-if-changed=../data/reference");
    // An edit moves neither of those, so without these a modified engine
    // kept the clean hash of the last build.
    for dir in ["grid-core", "grid-adequacy", "grid-stability", "grid-cli"] {
        println!("cargo:rerun-if-changed=../{dir}/src");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
