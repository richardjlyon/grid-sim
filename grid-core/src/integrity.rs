//! Data-pack integrity: verifying pack files against the committed
//! checksum manifests (`data/packs/*.sha256`) at the point of use —
//! the machine check of the ADR-5 reproducibility identity
//! `results = f(scenario, data-pack checksum, engine git hash)`
//! (openspec/changes/data-pack-integrity).
//!
//! ## Scope: how a file is recognised as a pack file
//!
//! Walking up from the file's own path, the first ancestor directory
//! holding a `packs/` child that contains `*.sha256` manifests is the
//! pack tree's root (the repository's `data/` directory in practice —
//! this covers both `data/packs/...` and `data/weather/...` inputs).
//! Every file under such a tree must be listed in a manifest there and
//! match its pinned hash; a file outside any such tree (synthetic test
//! fixtures, user-supplied files) is out of scope and untouched.
//!
//! Manifest entries are `shasum -a 256` lines with paths relative to
//! `data/packs/` (including `../weather/...` forms) — exactly what the
//! committed manifests contain.
//!
//! Per design D1 the check is per file, on open (O(file size), small
//! against a 40-year dispatch); a per-process cache of verified digests
//! is the named upgrade path if a sweep profile ever demands it. There
//! is no escape hatch: an unverifiable pack is a broken pack.

use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::GridError;

/// Where a file stands relative to the committed pack manifests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackStatus {
    /// Not under any manifested data-pack tree: out of scope.
    Ungoverned,
    /// Pinned by a committed manifest.
    Listed {
        /// The manifest file that lists it.
        manifest: PathBuf,
        /// The pinned lower-case hex SHA-256.
        expected_sha256: String,
    },
    /// Under a manifested data-pack tree, but listed in no manifest
    /// there.
    Unlisted {
        /// The manifest directory consulted (`…/data/packs`).
        manifest_dir: PathBuf,
    },
}

/// Look `path` up in the committed pack manifests (see the module docs
/// for how the governing manifest directory is found). Purely lexical
/// on the path itself, so a missing file still resolves to its
/// manifest entry.
pub fn pack_status(path: &Path) -> Result<PackStatus, GridError> {
    let path = normalise(path);
    let Some(root) = governing_root(&path) else {
        return Ok(PackStatus::Ungoverned);
    };
    let manifest_dir = root.join("packs");
    let Ok(rel) = path.strip_prefix(&root) else {
        return Ok(PackStatus::Ungoverned);
    };
    let key = manifest_key(rel);

    let mut manifests: Vec<PathBuf> = std::fs::read_dir(&manifest_dir)
        .map_err(|e| GridError::PackManifestRead {
            path: manifest_dir.clone(),
            reason: e.to_string(),
        })?
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "sha256"))
        .collect();
    manifests.sort();

    for manifest in manifests {
        let text = std::fs::read_to_string(&manifest).map_err(|e| GridError::PackManifestRead {
            path: manifest.clone(),
            reason: e.to_string(),
        })?;
        for line in text.lines() {
            let Some((hash, entry)) = manifest_line(line) else {
                continue;
            };
            if entry == key {
                return Ok(PackStatus::Listed {
                    manifest,
                    expected_sha256: hash.to_ascii_lowercase(),
                });
            }
        }
    }
    Ok(PackStatus::Unlisted { manifest_dir })
}

/// Verify `path` against the committed manifests: pass untouched when
/// out of scope, otherwise refuse on drift, on absence from every
/// manifest, and on a pinned file missing locally (the refusal names
/// the fetch/build step that produces it — the error message is the
/// recovery instruction, design D2).
pub fn verify_pack_file(path: &Path) -> Result<(), GridError> {
    match pack_status(path)? {
        PackStatus::Ungoverned => Ok(()),
        PackStatus::Unlisted { manifest_dir } => Err(GridError::PackFileUnmanifested {
            path: path.to_path_buf(),
            manifest_dir,
        }),
        PackStatus::Listed {
            manifest,
            expected_sha256,
        } => {
            if !path.exists() {
                return Err(GridError::PackFileMissing {
                    path: path.to_path_buf(),
                    rebuild: rebuild_step(&manifest),
                    manifest,
                });
            }
            let observed = sha256_hex(path)?;
            if observed != expected_sha256 {
                return Err(GridError::PackFileHashMismatch {
                    path: path.to_path_buf(),
                    rebuild: rebuild_step(&manifest),
                    manifest,
                    expected: expected_sha256,
                    observed,
                });
            }
            Ok(())
        }
    }
}

/// Lower-case hex SHA-256 of a file's contents.
pub fn sha256_hex(path: &Path) -> Result<String, GridError> {
    let bytes = std::fs::read(path).map_err(|source| GridError::Io { source })?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

/// The fetch or build step that reproduces a pack, keyed by its
/// manifest file (the gb_t2m_pop incident is the template: a refusal
/// with a path and no instruction reports nothing).
pub fn rebuild_step(manifest: &Path) -> String {
    let stem = manifest
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let step = if stem == "reference" {
        "`scripts/update-reference-manifest.sh`, only if you changed the file on purpose (then \
         commit the file and the manifest together, with the reason); otherwise restore the \
         committed file with `git checkout -- data/reference`"
    } else if stem == "weather-gb-t2m-pop" {
        "`python scripts/era5-cf/derive_t2m_gb.py <repo-root>` (era5 venv; then \
         validate_t2m_gb.py — scripts/era5-cf/README.md, 'GB population-weighted t2m trace')"
    } else if stem == "2024" {
        "`grid-cli fetch-data --year 2024 --out data/packs/2024` (CF traces: scripts/era5-cf; \
         price traces: scripts/fetch-prices)"
    } else if stem.starts_with("era5") {
        "`python scripts/era5-cf/fetch_era5.py` (scripts/era5-cf/README.md)"
    } else if stem.starts_with("cf") {
        "the scripts/era5-cf derivation pipeline (derive_cf*.py; scripts/era5-cf/README.md)"
    } else if stem.starts_with("demand-tiled") || stem.starts_with("tiled-2024") {
        "scripts/tiled-2024 (build.py)"
    } else if stem == "demand-weather" || stem == "neso-demand" {
        "`python scripts/weather-demand/build.py <repo-root>` (inputs: data/PROVENANCE.md)"
    } else if stem.starts_with("entsoe") {
        "scripts/fetch-entsoe (bring-your-own ENTSO-E token; data/PROVENANCE.md)"
    } else if stem == "b4" || stem == "b6" {
        "scripts/fetch-b6 (fetch.py, then build.py)"
    } else if stem == "cbs-2024" {
        "scripts/fetch-cbs"
    } else if stem == "cp2030" {
        "scripts/cp2030-zonal"
    } else if stem == "etys" {
        "scripts/etys-boundary-2030"
    } else if stem == "fes2025" {
        "scripts/fes-pathway (fetch.py, then build.py)"
    } else {
        return format!(
            "the fetch/build pipeline recorded for this pack in data/PROVENANCE.md and \
             scripts/ (manifest {stem}.sha256)"
        );
    };
    step.to_owned()
}

/// Lexical path normalisation: fold `.` away and resolve `..` against
/// the preceding component where one exists. No filesystem access, so
/// a missing file still normalises.
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The first ancestor directory whose `packs/` child holds `*.sha256`
/// manifests, or `None` (out of scope).
fn governing_root(path: &Path) -> Option<PathBuf> {
    for ancestor in path.ancestors().skip(1) {
        let packs = ancestor.join("packs");
        if !packs.is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&packs) else {
            continue;
        };
        if entries
            .flatten()
            .any(|e| e.path().extension().is_some_and(|ext| ext == "sha256"))
        {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

/// The manifest-entry form of a path relative to the pack tree's root:
/// entries are relative to `data/packs/`, so `packs/2024/x` becomes
/// `2024/x` and `weather/y` becomes `../weather/y`.
fn manifest_key(rel: &Path) -> String {
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts.first().map(String::as_str) == Some("packs") {
        parts[1..].join("/")
    } else {
        format!("../{}", parts.join("/"))
    }
}

/// Parse one `shasum -a 256` manifest line into (hash, entry path);
/// `None` for blanks and malformed lines.
fn manifest_line(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let (hash, rest) = line.split_once(char::is_whitespace)?;
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    // `shasum` marks binary-mode entries with a leading `*`.
    let entry = rest.trim_start().trim_start_matches('*');
    (!entry.is_empty()).then_some((hash, entry))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn manifest_keys_match_the_committed_entry_forms() {
        assert_eq!(
            manifest_key(Path::new("packs/2024/processed/demand_2024.parquet")),
            "2024/processed/demand_2024.parquet"
        );
        assert_eq!(
            manifest_key(Path::new("weather/gb_t2m_pop.parquet")),
            "../weather/gb_t2m_pop.parquet"
        );
    }

    #[test]
    fn normalise_folds_dot_and_dotdot() {
        assert_eq!(
            normalise(Path::new("./data/packs/../packs/2024/x.parquet")),
            Path::new("data/packs/2024/x.parquet")
        );
    }

    #[test]
    fn manifest_lines_parse_and_reject_malformed() {
        let hash = "de1188091b4628524cabaca167c0921c832ad77183a72c6ac967e09e77af6f37";
        assert_eq!(
            manifest_line(&format!("{hash}  ../weather/gb_t2m_pop.parquet")),
            Some((hash, "../weather/gb_t2m_pop.parquet"))
        );
        assert_eq!(
            manifest_line(&format!("{hash}  *2024/raw/x.csv")),
            Some((hash, "2024/raw/x.csv"))
        );
        assert_eq!(manifest_line(""), None);
        assert_eq!(manifest_line("not-a-hash  path"), None);
    }

    #[test]
    fn rebuild_step_names_the_t2m_derivation_for_the_weather_pack() {
        let step = rebuild_step(Path::new("data/packs/weather-gb-t2m-pop.sha256"));
        assert!(step.contains("derive_t2m_gb.py"), "{step}");
    }
}
