//! The name of a build as the title bar shows it. Shared by `build.rs`, which works it out from git, and
//! (for its tests) the program.

/// `0.10.6` for a build of the release tag itself; `0.10.6+3ac9c7e` for any other commit (the version of
/// the last release in `Cargo.toml` and the commit's short hash), with `-dirty` added when files that git
/// tracks were changed. Without git (a source archive) just the version.
pub fn label(version: &str, on_release_tag: bool, hash: Option<&str>, dirty: bool) -> String {
    match hash {
        Some(hash) if !on_release_tag => format!("{version}+{hash}{}", if dirty { "-dirty" } else { "" }),
        Some(_) if dirty => format!("{version}-dirty"),
        _ => version.to_string(),
    }
}

/// Whether one of `tags` (names, one per line) is the release tag of `version`.
pub fn has_release_tag(tags: &str, version: &str) -> bool {
    let want = format!("v{version}");
    tags.lines().any(|t| t.trim() == want)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_of_the_release_tag_shows_the_plain_version() {
        assert_eq!(label("0.10.6", true, Some("3ac9c7e"), false), "0.10.6");
    }

    #[test]
    fn any_other_commit_shows_the_version_of_the_last_release_and_its_hash() {
        assert_eq!(label("0.10.6", false, Some("3ac9c7e"), false), "0.10.6+3ac9c7e");
        assert_eq!(label("0.10.6", false, Some("3ac9c7e"), true), "0.10.6+3ac9c7e-dirty");
    }

    #[test]
    fn a_tagged_build_with_changed_files_is_not_called_clean() {
        assert_eq!(label("0.10.6", true, Some("3ac9c7e"), true), "0.10.6-dirty");
    }

    #[test]
    fn a_release_candidate_is_a_release_tag_of_its_own_version() {
        assert!(has_release_tag("v0.11.0-rc.1\nv0.10.7\n", "0.11.0-rc.1"));
        assert!(!has_release_tag("v0.11.0-rc.1\n", "0.11.0"), "the final version is not the candidate");
        assert_eq!(label("0.11.0-rc.1", true, Some("3ac9c7e"), false), "0.11.0-rc.1");
        assert_eq!(label("0.11.0-rc.1", false, Some("3ac9c7e"), false), "0.11.0-rc.1+3ac9c7e");
    }

    #[test]
    fn without_git_it_is_the_version() {
        assert_eq!(label("0.10.6", false, None, false), "0.10.6");
    }

    #[test]
    fn only_the_tag_of_this_version_counts_as_the_release() {
        assert!(has_release_tag("v0.10.5\nv0.10.6\n", "0.10.6"));
        assert!(!has_release_tag("preview\nv0.10.5\n", "0.10.6"));
        assert!(!has_release_tag("", "0.10.6"));
    }
}
