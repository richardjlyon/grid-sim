//! What engine version a build can name, and what a run says when it
//! cannot (F-36).
//!
//! Shared by `build.rs` (through `#[path]`) and the program, so the rule is
//! written once and tested once.

/// What the build could find out about its own version.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)] // built by build.rs; the program only reads the stamp it makes
pub struct EngineVersion {
    /// The text stamped into every output.
    pub stamp: String,
    /// False when no commit could be named, or the tree had changes the
    /// commit does not hold.
    pub citable: bool,
}

/// Whether `git status --porcelain` output shows a changed tree. Untracked
/// files are not changes to the engine's own files, so a tree whose only
/// difference is one is not changed (Git's `describe --dirty` draws the
/// line the same way, R3-m10).
#[allow(dead_code)] // used by build.rs only
pub fn tree_changed(porcelain: &str) -> bool {
    porcelain
        .lines()
        .any(|line| !line.is_empty() && !line.starts_with("??"))
}

/// Choose the stamp. Git wins; failing that, the commit the public export
/// wrote into `ENGINE_VERSION`; failing that, `unknown`.
#[allow(dead_code)] // used by build.rs only
pub fn resolve(
    git_hash: Option<&str>,
    git_dirty: bool,
    version_file: Option<&str>,
) -> EngineVersion {
    if let Some(hash) = git_hash {
        // A build from a changed tree is not the commit it names (R3-m10).
        let suffix = if git_dirty { "-dirty" } else { "" };
        return EngineVersion {
            stamp: format!("{hash}{suffix}"),
            citable: !git_dirty,
        };
    }
    let from_file = version_file
        .map(str::trim)
        .filter(|text| text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit()));
    match from_file {
        Some(hash) => EngineVersion {
            stamp: hash.to_owned(),
            citable: true,
        },
        None => EngineVersion {
            stamp: "unknown".to_owned(),
            citable: false,
        },
    }
}

/// The sentence a run prints, and writes into its summary, when the
/// engine version is not known or the build is from a changed tree. `None`
/// for a build that knows its commit and had no changes.
pub fn unknown_version_notice(stamp: &str) -> Option<&'static str> {
    if stamp == "unknown" {
        return Some(
            "the engine version is unknown (this build had neither Git nor an ENGINE_VERSION \
             file), so this result cannot be cited",
        );
    }
    stamp.ends_with("-dirty").then_some(
        "this build was made from a tree that had changed since the named commit, so \
         this result cannot be cited",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn git_names_the_version_when_it_can() {
        let v = resolve(
            Some(COMMIT),
            false,
            Some("ffffffffffffffffffffffffffffffffffffffff\n"),
        );
        assert_eq!(v.stamp, COMMIT);
        assert!(v.citable);
        let dirty = resolve(Some(COMMIT), true, None);
        assert_eq!(dirty.stamp, format!("{COMMIT}-dirty"));
        // R3-m10: a build from a changed tree is not the commit it names.
        assert!(!dirty.citable);
    }

    #[test]
    fn with_no_git_the_export_file_names_the_version() {
        let v = resolve(None, false, Some(&format!("{COMMIT}\n")));
        assert_eq!(v.stamp, COMMIT);
        assert!(v.citable);
    }

    #[test]
    fn with_neither_the_version_is_unknown_and_not_citable() {
        let v = resolve(None, false, None);
        assert_eq!(v.stamp, "unknown");
        assert!(!v.citable);
        // An empty or junk file names nothing.
        assert_eq!(resolve(None, false, Some("  \n")).stamp, "unknown");
        assert_eq!(resolve(None, false, Some("not a commit")).stamp, "unknown");
    }

    #[test]
    fn only_an_unknown_stamp_earns_the_notice() {
        assert_eq!(unknown_version_notice(COMMIT), None);
        // R3-m10: a build from a changed tree earns a notice of its own.
        let dirty = unknown_version_notice(&format!("{COMMIT}-dirty")).unwrap();
        assert!(
            dirty.contains("changed") && dirty.contains("cannot be cited"),
            "{dirty}"
        );
        let notice = unknown_version_notice("unknown").unwrap();
        assert!(
            notice.contains("unknown") && notice.contains("cannot be cited"),
            "{notice}"
        );
    }

    #[test]
    fn a_tree_whose_only_difference_is_an_untracked_file_is_not_changed() {
        assert!(!tree_changed(""));
        assert!(!tree_changed("?? .claude/settings.local.json"));
        assert!(!tree_changed("?? a.txt\n?? dir/"));
    }

    #[test]
    fn a_changed_tracked_file_still_marks_the_tree_changed() {
        assert!(tree_changed(" M grid-core/src/lib.rs"));
        assert!(tree_changed("M  grid-core/src/lib.rs"));
        assert!(tree_changed("A  new.rs"));
        assert!(tree_changed(" D gone.rs"));
        // A changed file among untracked ones still counts.
        assert!(tree_changed("?? other.txt\n M grid-core/src/lib.rs"));
    }
}
