//! HTTP fetching with retry and exponential backoff.
//!
//! The only network access in the whole tool (docs/05: the pack is
//! fetched and built locally, never shipped). Fixed URLs, no
//! authentication, blocking requests via `ureq`. Overnight-friendly:
//! transient failures (transport errors, HTTP 408/429/5xx) are retried
//! with exponential backoff; anything else fails fast. Existing raw
//! files are never re-fetched (resume semantics live in the caller).

use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::error::FetchDataError;

/// Retry attempts per URL (first try + 4 retries).
const ATTEMPTS: u32 = 5;
/// Backoff before retry attempt `n` (attempts are numbered from 2) is
/// `BASE_BACKOFF_SECS << (n - 1)`: 8 s, 16 s, 32 s, 64 s.
const BASE_BACKOFF_SECS: u64 = 4;
/// Per-request timeout. The largest source (a monthly FUELHH chunk,
/// ~6 MB) downloads in seconds; five minutes matches the Python scripts.
const TIMEOUT_SECS: u64 = 300;
/// Response-size ceiling: comfortably above the ~6 MB monthly chunks,
/// far below anything pathological.
const MAX_RESPONSE_BYTES: u64 = 256 * 1024 * 1024;

/// GET `url` and return the response body.
///
/// Retries transient failures with exponential backoff; returns
/// [`FetchDataError::Fetch`] carrying the final error once retries are
/// exhausted, or immediately for non-transient failures.
pub fn get(url: &str) -> Result<Vec<u8>, FetchDataError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(TIMEOUT_SECS)))
        .build()
        .into();

    let mut last_error = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            let backoff = BASE_BACKOFF_SECS << (attempt - 1);
            eprintln!("  retry {attempt}/{ATTEMPTS} for {url} in {backoff}s ({last_error})");
            std::thread::sleep(Duration::from_secs(backoff));
        }
        match agent.get(url).call() {
            Ok(mut response) => {
                return response
                    .body_mut()
                    .with_config()
                    .limit(MAX_RESPONSE_BYTES)
                    .read_to_vec()
                    .map_err(|e| FetchDataError::Fetch {
                        url: url.to_owned(),
                        attempts: attempt,
                        reason: format!("reading response body: {e}"),
                    });
            }
            Err(ureq::Error::StatusCode(code)) if is_transient_status(code) => {
                last_error = format!("HTTP {code}");
            }
            Err(ureq::Error::StatusCode(code)) => {
                return Err(FetchDataError::Fetch {
                    url: url.to_owned(),
                    attempts: attempt,
                    reason: format!("HTTP {code} (not retryable)"),
                });
            }
            Err(transport) => {
                last_error = transport.to_string();
            }
        }
    }
    Err(FetchDataError::Fetch {
        url: url.to_owned(),
        attempts: ATTEMPTS,
        reason: last_error,
    })
}

/// A pinned hash for a fetch target, from a committed pack manifest
/// (data-pack-integrity D3). Used twice: to verify a pre-existing file
/// before resume trusts it, and to verify a freshly arrived body before
/// it is written — which also closes the redirect hole (ureq follows
/// redirects, so whatever arrives is checked against what the manifest
/// expects, wherever it came from).
pub struct Expectation {
    /// The manifest that pins the file.
    pub manifest: PathBuf,
    /// The pinned lower-case hex SHA-256.
    pub sha256: String,
}

/// What resume should do with a pre-existing file, given its pinned
/// expectation.
pub enum Disposition {
    /// The hash matches: keep it, no re-fetch (resumability preserved).
    Keep,
    /// Truncated, corrupt or drifted: re-fetch this file only.
    Refetch {
        /// The hash of the file found on disk.
        observed: String,
    },
}

/// Hash a pre-existing file against its pinned expectation
/// (data-pack-integrity: resume trusts nothing it has not hashed).
pub fn existing_file_disposition(
    path: &Path,
    expected: &Expectation,
) -> Result<Disposition, FetchDataError> {
    let bytes = std::fs::read(path).map_err(|source| FetchDataError::io(path, source))?;
    let observed = format!("{:x}", Sha256::digest(&bytes));
    if observed == expected.sha256 {
        Ok(Disposition::Keep)
    } else {
        Ok(Disposition::Refetch { observed })
    }
}

/// Verify a freshly fetched body against its pinned expectation before
/// anything is written; a mismatch refuses the file entirely.
pub fn verify_fetched_body(
    url: &str,
    path: &Path,
    body: &[u8],
    expected: &Expectation,
) -> Result<(), FetchDataError> {
    let observed = format!("{:x}", Sha256::digest(body));
    if observed != expected.sha256 {
        return Err(FetchDataError::FetchedHashMismatch {
            url: url.to_owned(),
            path: path.to_path_buf(),
            manifest: expected.manifest.clone(),
            expected: expected.sha256.clone(),
            observed,
        });
    }
    Ok(())
}

/// GET `url` into `path`, unless `path` already exists and can be
/// trusted. Resume semantics: with no pinned `expected` hash a
/// previously fetched raw file is authoritative (Elexon revises
/// published data, and re-fetching would silently change the pack);
/// with one, the existing file is hashed first — kept on a match,
/// re-fetched on a mismatch — and any freshly arrived body must match
/// before it is written. Returns whether a fetch happened.
pub fn get_to_file(
    url: &str,
    path: &Path,
    expected: Option<&Expectation>,
) -> Result<bool, FetchDataError> {
    if path.exists() {
        match expected {
            None => {
                println!("skip (exists): {}", path.display());
                return Ok(false);
            }
            Some(pinned) => match existing_file_disposition(path, pinned)? {
                Disposition::Keep => {
                    println!(
                        "skip (exists, verified against {}): {}",
                        pinned.manifest.display(),
                        path.display()
                    );
                    return Ok(false);
                }
                Disposition::Refetch { observed } => println!(
                    "re-fetching {}: existing file does not match {} (expected sha256 {}, \
                     observed {observed})",
                    path.display(),
                    pinned.manifest.display(),
                    pinned.sha256
                ),
            },
        }
    }
    println!("fetching {url}");
    let body = get(url)?;
    if let Some(pinned) = expected {
        verify_fetched_body(url, path, &body, pinned)?;
    }
    // Write via a temp name so an interrupted run never leaves a partial
    // file that a resume would then trust.
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, &body).map_err(|source| FetchDataError::io(&tmp, source))?;
    std::fs::rename(&tmp, path).map_err(|source| FetchDataError::io(path, source))?;
    println!("  {} bytes -> {}", body.len(), path.display());
    Ok(true)
}

/// Transient HTTP statuses worth a retry: timeout, throttling, server
/// errors.
fn is_transient_status(code: u16) -> bool {
    code == 408 || code == 429 || (500..=599).contains(&code)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn transient_statuses_are_the_retryable_set() {
        for code in [408, 429, 500, 502, 503, 504, 599] {
            assert!(is_transient_status(code), "{code} should be transient");
        }
        for code in [200, 301, 400, 401, 403, 404, 410] {
            assert!(!is_transient_status(code), "{code} should not be transient");
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("grid-sim-fetch-resume-tests");
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    /// Task 2.1 (data-pack-integrity): a truncated pre-existing raw
    /// file fails verification against its pinned hash and is marked
    /// for re-fetch, never consumed.
    #[test]
    fn resume_refetches_a_truncated_manifested_file() {
        let full = b"the complete raw response body";
        let pinned = format!("{:x}", sha2::Sha256::digest(full));
        let path = scratch("truncated.csv");
        std::fs::write(&path, &full[..10]).unwrap(); // truncated
        let expected = Expectation {
            manifest: std::path::PathBuf::from("data/packs/demo.sha256"),
            sha256: pinned,
        };
        match existing_file_disposition(&path, &expected).unwrap() {
            Disposition::Refetch { observed } => {
                assert_ne!(observed, expected.sha256);
            }
            Disposition::Keep => panic!("a truncated file must be re-fetched, not kept"),
        }
    }

    /// Task 2.2 (data-pack-integrity): an intact pre-existing file is
    /// kept without any network access — the check must not defeat
    /// resumability. The URL here is unreachable on purpose: any fetch
    /// attempt would fail the test.
    #[test]
    fn resume_keeps_an_intact_manifested_file_without_fetching() {
        let body = b"the complete raw response body";
        let path = scratch("intact.csv");
        std::fs::write(&path, body).unwrap();
        let expected = Expectation {
            manifest: std::path::PathBuf::from("data/packs/demo.sha256"),
            sha256: format!("{:x}", sha2::Sha256::digest(body)),
        };
        let fetched = get_to_file("http://unreachable.invalid/x", &path, Some(&expected)).unwrap();
        assert!(!fetched, "an intact verified file must not be re-fetched");
    }

    /// Legacy path: a pre-existing file no manifest pins is trusted
    /// as before (Elexon revises published data — the fetched file is
    /// authoritative), again without network access.
    #[test]
    fn resume_trusts_an_unmanifested_existing_file() {
        let path = scratch("unpinned.csv");
        std::fs::write(&path, b"whatever was fetched").unwrap();
        let fetched = get_to_file("http://unreachable.invalid/x", &path, None).unwrap();
        assert!(!fetched);
    }
}
