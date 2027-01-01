//! m-10: the committed checksum manifests are the repository's statement
//! of what the data is. CI excused itself from checking them on the
//! grounds of "4 stale parquet pins" that were re-pinned in August 2026.
//! This checks every listed file that is present on this machine.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use grid_core::integrity::sha256_hex;

#[test]
fn every_present_pack_file_matches_its_manifest() {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/packs");
    let mut pinned: Vec<(PathBuf, String)> = Vec::new();
    for entry in std::fs::read_dir(&packs).unwrap() {
        let manifest = entry.unwrap().path();
        if manifest.extension().is_none_or(|e| e != "sha256") {
            continue;
        }
        for line in std::fs::read_to_string(&manifest).unwrap().lines() {
            let Some((hash, rel)) = line.split_once(char::is_whitespace) else {
                continue;
            };
            let path = packs.join(rel.trim_start().trim_start_matches('*'));
            if path.exists() {
                pinned.push((path, hash.to_owned()));
            }
        }
    }
    println!("checking {} files", pinned.len());
    let queue = Mutex::new(pinned);
    let bad = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let Some((path, hash)) = queue.lock().unwrap().pop() else {
                        break;
                    };
                    if sha256_hex(&path).unwrap() != hash {
                        bad.lock().unwrap().push(path);
                    }
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(
        bad.is_empty(),
        "files that differ from their manifest: {bad:#?}"
    );
}

/// R3-M11: every file in `data/reference/` is listed in
/// `data/packs/reference.sha256`, with the hash of the file as committed, and
/// the manifest lists nothing that is not there. To change a reference file
/// on purpose, run `scripts/update-reference-manifest.sh`.
#[test]
fn the_reference_manifest_lists_every_reference_file_with_its_hash() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let manifest = std::fs::read_to_string(root.join("data/packs/reference.sha256"))
        .expect("data/packs/reference.sha256 is missing");
    let mut listed = std::collections::BTreeMap::new();
    for line in manifest.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, rel) = line.split_once(char::is_whitespace).unwrap();
        let name = rel
            .trim_start()
            .strip_prefix("../reference/")
            .unwrap_or_else(|| panic!("not a reference path: {rel}"));
        listed.insert(name.to_owned(), hash.to_owned());
    }
    let mut on_disk = Vec::new();
    for entry in std::fs::read_dir(root.join("data/reference")).unwrap() {
        let path = entry.unwrap().path();
        on_disk.push(path.file_name().unwrap().to_string_lossy().into_owned());
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let hash = listed
            .get(&name)
            .unwrap_or_else(|| panic!("{name} is not in reference.sha256"));
        assert_eq!(&sha256_hex(&path).unwrap(), hash, "{name} has changed");
    }
    on_disk.sort();
    assert_eq!(
        listed.keys().cloned().collect::<Vec<_>>(),
        on_disk,
        "the manifest and the folder list different files"
    );
}
