//! Git invocations: default-branch discovery, bare cloning, and metadata reads.
//!
//! Twig shells out to the `git` executable rather than reimplementing Git.

use std::path::Path;

use crate::error::{Error, Result};
use crate::process::{self, Output};

/// The Git executable name (resolved via `PATH`).
const GIT: &str = "git";

/// Is `git` available on `PATH`?
pub fn is_available() -> std::io::Result<bool> {
    process::is_available(GIT)
}

/// Determine the remote's default branch via `git ls-remote --symref <url> HEAD`.
///
/// Parses the `ref: refs/heads/<name>\tHEAD` line. A network failure surfaces as
/// [`Error::Git`]; an unparseable response as [`Error::DefaultBranch`].
pub fn default_branch(url: &str, verbose: bool) -> Result<String> {
    // Bound HTTP hangs; SSH is bounded by its own ConnectTimeout.
    let out = run(
        [
            "-c",
            "http.lowSpeedLimit=1000",
            "-c",
            "http.lowSpeedTime=20",
            "ls-remote",
            "--symref",
            "--",
            url,
            "HEAD",
        ],
        None,
        verbose,
    )?;
    for line in out.stdout.lines() {
        if let Some(rest) = line.strip_prefix("ref:") {
            let rest = rest.trim();
            if let Some(refname) = rest.split_whitespace().next() {
                if let Some(branch) = refname.strip_prefix("refs/heads/") {
                    return Ok(branch.to_string());
                }
            }
        }
    }
    Err(Error::DefaultBranch(url.to_string()))
}

/// `git clone --bare --quiet <url> <git_dir>`
pub fn clone_bare(url: &str, git_dir: &Path, verbose: bool) -> Result<()> {
    let out = run(
        [
            "clone".as_ref(),
            "--bare".as_ref(),
            "--quiet".as_ref(),
            "--".as_ref(),
            url.as_ref(),
            git_dir.as_os_str(),
        ],
        None,
        verbose,
    )?;
    check(out)
}

/// Set the fetch refspec so origin branches map to `refs/remotes/origin/*`.
///
/// A `--bare` clone sets `fetch = +refs/heads/*:refs/heads/*`; worktree branch
/// tracking needs `+refs/heads/*:refs/remotes/origin/*`, so we set it and fetch
/// explicitly. Do not "simplify" these two steps away.
pub fn set_fetch_refspec(git_dir: &Path, verbose: bool) -> Result<()> {
    let out = run(
        [
            "--git-dir".as_ref(),
            git_dir.as_os_str(),
            "config".as_ref(),
            "remote.origin.fetch".as_ref(),
            "+refs/heads/*:refs/remotes/origin/*".as_ref(),
        ],
        None,
        verbose,
    )?;
    check(out)
}

/// `git --git-dir <git_dir> branch --set-upstream-to=origin/<branch> -- <branch>`
///
/// The bare clone creates `refs/heads/<branch>` without any tracking config, so a
/// worktree on it has no upstream and `git pull` refuses to run. Point it at the
/// remote-tracking ref populated by [`set_fetch_refspec`] + [`fetch_origin`].
/// Idempotent: re-running with the same value succeeds.
pub fn set_upstream(git_dir: &Path, branch: &str, verbose: bool) -> Result<()> {
    let upstream = format!("--set-upstream-to=origin/{branch}");
    let out = run(
        [
            "--git-dir".as_ref(),
            git_dir.as_os_str(),
            "branch".as_ref(),
            upstream.as_ref(),
            "--".as_ref(),
            branch.as_ref(),
        ],
        None,
        verbose,
    )?;
    check(out)
}

/// `git --git-dir <git_dir> fetch --quiet origin`
pub fn fetch_origin(git_dir: &Path, verbose: bool) -> Result<()> {
    let out = run(
        [
            "--git-dir".as_ref(),
            git_dir.as_os_str(),
            "fetch".as_ref(),
            "--quiet".as_ref(),
            "origin".as_ref(),
        ],
        None,
        verbose,
    )?;
    check(out)
}

/// Read `remote.origin.url` from a bare repository, if set.
pub fn read_remote_url(git_dir: &Path, verbose: bool) -> Result<Option<String>> {
    let out = run(
        [
            "--git-dir".as_ref(),
            git_dir.as_os_str(),
            "config".as_ref(),
            "--get".as_ref(),
            "remote.origin.url".as_ref(),
        ],
        None,
        verbose,
    )?;
    if out.success {
        let value = out.stdout.trim();
        if value.is_empty() {
            Ok(None)
        } else {
            Ok(Some(value.to_string()))
        }
    } else {
        // `--get` exits non-zero when the key is absent; treat that as None.
        Ok(None)
    }
}

/// Is the given directory a bare Git repository?
pub fn is_bare(git_dir: &Path, verbose: bool) -> bool {
    match run(
        [
            "--git-dir".as_ref(),
            git_dir.as_os_str(),
            "rev-parse".as_ref(),
            "--is-bare-repository".as_ref(),
        ],
        None,
        verbose,
    ) {
        Ok(out) => out.success && out.stdout.trim() == "true",
        Err(_) => false,
    }
}

/// Does the worktree's Git linkage resolve back into the given git dir?
pub fn worktree_links_to(worktree: &Path, git_dir: &Path, verbose: bool) -> bool {
    match run(
        [
            "-C".as_ref(),
            worktree.as_os_str(),
            "rev-parse".as_ref(),
            "--git-dir".as_ref(),
        ],
        None,
        verbose,
    ) {
        Ok(out) if out.success => {
            let resolved = Path::new(out.stdout.trim());
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|_| resolved.to_path_buf());
            let base = git_dir
                .canonicalize()
                .unwrap_or_else(|_| git_dir.to_path_buf());
            resolved.starts_with(&base)
        }
        _ => false,
    }
}

fn run<I, S>(args: I, cwd: Option<&Path>, verbose: bool) -> Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Ok(process::run(GIT, args, cwd, verbose)?)
}

fn check(out: Output) -> Result<()> {
    if out.success {
        Ok(())
    } else {
        Err(Error::Git {
            status: out.status,
            stderr: out.stderr.trim().to_string(),
        })
    }
}

/// Prune stale worktree administrative entries (safe: only clears records whose
/// working directory is already gone). Failure is non-fatal.
pub fn prune_worktrees(git_dir: &Path, verbose: bool) {
    let _ = run(
        [
            "--git-dir".as_ref(),
            git_dir.as_os_str(),
            "worktree".as_ref(),
            "prune".as_ref(),
        ],
        None,
        verbose,
    );
}
