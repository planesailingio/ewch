//! Grove invocations.
//!
//! Ewch uses Grove as the worktree engine only. It runs `grove add <branch>`
//! from inside the repository directory so Grove discovers the bare repo at
//! `<repo_dir>/.git`.

use std::path::Path;

use crate::error::{Error, Result};
use crate::process;

/// The Grove executable name (resolved via `PATH`).
const GROVE: &str = "grove";

/// Is `grove` available on `PATH`?
pub fn is_available() -> std::io::Result<bool> {
    process::is_available(GROVE)
}

/// `grove add <branch>` run with `cwd = repo_dir`.
pub fn add_worktree(repo_dir: &Path, branch: &str, verbose: bool) -> Result<()> {
    let out = process::run(GROVE, ["add", "--", branch], Some(repo_dir), verbose)?;
    if out.success {
        Ok(())
    } else {
        Err(Error::Grove {
            status: out.status,
            stderr: out.stderr.trim().to_string(),
        })
    }
}
