//! Between releases, `main` must not report the last released version (#456).
//!
//! A plain `X.Y.Z` is only truthful on the commit tagged `vX.Y.Z`: every
//! commit after it carries a pre-release marker (`X.Y.(Z+1)-dev`) until the
//! next release strips it. Without tags (shallow CI checkouts, source
//! tarballs) there is nothing to compare against, so this is a no-op rather
//! than a false alarm.

use std::process::Command;

/// Run `git` in this crate and return its trimmed stdout when it succeeds.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn release_core(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

#[test]
fn off_release_main_reports_a_development_version() {
    let Some(tag) = git(&["describe", "--tags", "--abbrev=0", "--match", "v[0-9]*"]) else {
        return; // No git history or tags to compare against.
    };
    let Some(ahead) = git(&["rev-list", "--count", &format!("{tag}..HEAD")])
        .and_then(|count| count.parse::<u32>().ok())
    else {
        return;
    };

    let released = tag.trim_start_matches('v');
    let reported = env!("CARGO_PKG_VERSION");
    if ahead == 0 {
        assert_eq!(
            reported, released,
            "the release commit must report its release version"
        );
        return;
    }

    assert!(
        reported.contains('-'),
        "{ahead} commits after {tag}, but the build still reports `{reported}`; \
         bump the workspace version to the next pre-release (`-dev`) so it cannot \
         be mistaken for the release"
    );
    assert!(
        release_core(reported) > release_core(released),
        "`{reported}` must be a pre-release of the release after {tag}, not of {released}"
    );
}
