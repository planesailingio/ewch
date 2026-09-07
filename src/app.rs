//! Command orchestration: the `clone`, `vscode-config`, and `config` flows.
//!
//! All validation (parse, path resolution, preflight, existing-directory
//! checks) happens before any filesystem mutation. On partial failure Twig
//! leaves the disk as-is and reports what completed, so a re-run can resume.

use std::path::Path;

use anyhow::{anyhow, Context, Result};

use crate::cli::{CloneArgs, VscodeArgs};
use crate::config::Config;
use crate::error::Error;
use crate::layout::Layout;
use crate::output;
use crate::remote::{self, GitRemote};
use crate::workspace::{self, WriteOutcome};
use crate::{git, grove};

/// Verify both `git` and `grove` are available before doing anything else.
fn preflight() -> Result<()> {
    if !git::is_available().context("checking for git")? {
        return Err(Error::GitMissing.into());
    }
    if !grove::is_available().context("checking for grove")? {
        return Err(Error::GroveMissing.into());
    }
    Ok(())
}

/// The state of a computed destination directory.
enum Destination {
    /// Nothing there — a fresh clone.
    Fresh,
    /// A valid Twig repo for this remote, with the requested worktree present.
    Complete,
    /// A valid Twig repo for this remote, but the worktree is missing/broken.
    ResumeWorktree,
    /// Something else — refuse to touch it.
    Unrelated,
}

fn classify_destination(
    layout: &Layout,
    remote: &GitRemote,
    branch: &str,
    verbose: bool,
) -> Destination {
    let repo_dir = layout.repo_dir(remote);
    let git_dir = layout.git_dir(remote);
    if !repo_dir.exists() {
        return Destination::Fresh;
    }
    // Directory exists. Is it our bare repo for this remote?
    if !git_dir.is_dir() || !git::is_bare(&git_dir, verbose) {
        return Destination::Unrelated;
    }
    let matches_remote = match git::read_remote_url(&git_dir, verbose) {
        Ok(Some(url)) => match GitRemote::parse(&url) {
            Ok(parsed) => &parsed == remote,
            Err(_) => false,
        },
        _ => false,
    };
    if !matches_remote {
        return Destination::Unrelated;
    }

    let worktree = layout.worktree_dir(remote, branch);
    let worktree_ok =
        worktree.join(".git").is_file() && git::worktree_links_to(&worktree, &git_dir, verbose);
    if worktree_ok {
        Destination::Complete
    } else {
        Destination::ResumeWorktree
    }
}

/// The `twig clone` command.
pub fn clone(args: CloneArgs) -> Result<()> {
    let verbose = args.verbose;

    // 1. Parse the remote (no side effects).
    let remote = GitRemote::parse(&args.repository)?;

    // 2. Resolve the layout.
    let config = Config::load().context("loading configuration")?;
    let root = config.resolve_root(args.root.as_deref());
    let layout = Layout::new(&root);
    // A relative root would make destinations depend on the current directory,
    // breaking the "deterministic home" guarantee.
    if !layout.root().is_absolute() {
        return Err(Error::RelativeRoot(root).into());
    }
    let repo_dir = layout.repo_dir(&remote);
    let git_dir = layout.git_dir(&remote);

    // 3. Determine the branch (explicit flag skips the network).
    //
    // A branch becomes both a `grove add` argument and a path component, so it
    // is validated exactly like a URL segment. The only value that skips
    // validation is the offline dry-run placeholder, which is never used as a
    // path or argument.
    let branch = match &args.branch {
        Some(b) => {
            remote::validate_branch(b)?;
            b.clone()
        }
        None if args.dry_run => match git::default_branch(&args.repository, verbose) {
            Ok(b) => {
                remote::validate_branch(&b)?;
                b
            }
            // Dry-run must still work offline.
            Err(_) => "(unresolved — would query remote)".to_string(),
        },
        None => {
            // Preflight before the network call so a missing tool fails fast.
            preflight()?;
            let b = git::default_branch(&args.repository, verbose)
                .with_context(|| format!("resolving default branch for {}", args.repository))?;
            remote::validate_branch(&b)?;
            b
        }
    };
    let worktree_dir = layout.worktree_dir(&remote, &branch);

    // 4. Dry-run: describe and stop.
    if args.dry_run {
        output::dry_run(
            &args.repository,
            &remote.host,
            &remote.namespace.join("/"),
            &remote.repository,
            &repo_dir,
            &branch,
            &worktree_dir,
        );
        return Ok(());
    }

    // 5. Preflight (idempotent if already run above).
    preflight()?;

    // 6. Existing-destination safety.
    match classify_destination(&layout, &remote, &branch, verbose) {
        Destination::Complete => {
            println!(
                "\nRepository already exists:\n  {}\n",
                output::display_path(&repo_dir)
            );
            println!("Use `twig` to manage the existing repository.");
            // Repos cloned by older versions may lack upstream tracking; the
            // call is idempotent, so repair it on every re-run.
            ensure_upstream(&git_dir, &branch, verbose);
            return Ok(());
        }
        Destination::Unrelated => {
            return Err(Error::UnrelatedDestination(repo_dir).into());
        }
        Destination::ResumeWorktree => {
            output::row("Repository", &remote.slug());
            output::row("Location", &output::display_path(&repo_dir));
            output::row("Branch", &branch);
            println!();
            output::step_note("repository already present");
            // A prior run may have been interrupted after the bare clone but
            // before refs were fetched. Both steps are idempotent, so re-run
            // them to repair a partial clone before creating the worktree.
            git::set_fetch_refspec(&git_dir, verbose)?;
            git::fetch_origin(&git_dir, verbose)?;
            return finish_worktree(
                &repo_dir,
                &git_dir,
                &remote,
                &branch,
                &worktree_dir,
                verbose,
            );
        }
        Destination::Fresh => {}
    }

    // 7. Mutate. Summary ticks are printed per completed step.
    output::row("Repository", &remote.slug());
    output::row("Location", &output::display_path(&repo_dir));
    output::row("Branch", &branch);
    println!();

    std::fs::create_dir_all(&repo_dir)
        .with_context(|| format!("creating {}", repo_dir.display()))?;

    git::clone_bare(&args.repository, &git_dir, verbose)
        .with_context(|| format!("cloning {} into {}", args.repository, git_dir.display()))?;
    git::set_fetch_refspec(&git_dir, verbose)?;
    git::fetch_origin(&git_dir, verbose)?;
    output::step_ok("repository cloned");

    finish_worktree(
        &repo_dir,
        &git_dir,
        &remote,
        &branch,
        &worktree_dir,
        verbose,
    )
}

/// Create the worktree, validate its linkage, refresh the workspace, and print
/// the final location.
fn finish_worktree(
    repo_dir: &Path,
    git_dir: &Path,
    remote: &GitRemote,
    branch: &str,
    worktree_dir: &Path,
    verbose: bool,
) -> Result<()> {
    if worktree_dir.join(".git").is_file() && git::worktree_links_to(worktree_dir, git_dir, verbose)
    {
        output::step_note("worktree already present");
    } else {
        // A user may have deleted a worktree dir by hand, leaving a stale
        // registration that would make `grove add` fail. Pruning only clears
        // records whose directory is already gone, so it never loses data.
        git::prune_worktrees(git_dir, verbose);
        grove::add_worktree(repo_dir, branch, verbose).with_context(|| {
            format!(
                "bare repository is at {} but grove could not create the worktree; \
                 re-run `twig clone` or `cd {} && grove add {branch}`",
                git_dir.display(),
                repo_dir.display()
            )
        })?;
        if !git::worktree_links_to(worktree_dir, git_dir, verbose) {
            return Err(Error::WorktreeLinkage(worktree_dir.to_path_buf()).into());
        }
        output::step_ok("worktree created");
    }

    ensure_upstream(git_dir, branch, verbose);
    refresh_workspace(repo_dir, &remote.repository, Some(branch), verbose);

    println!("\n  {}", output::display_path(worktree_dir));
    Ok(())
}

/// Point the branch at `origin/<branch>` so `git pull`/`push` work in the
/// worktree. Non-fatal: the worktree is usable without it (e.g. `--branch`
/// names a branch that does not exist on the remote yet).
fn ensure_upstream(git_dir: &Path, branch: &str, verbose: bool) {
    match git::set_upstream(git_dir, branch, verbose) {
        Ok(()) => output::step_ok(&format!("tracking origin/{branch}")),
        Err(e) => output::step_note(&format!("could not set upstream for {branch}: {e}")),
    }
}

/// Refresh the VS Code workspace, reporting the outcome without failing the
/// whole command if VS Code isn't present.
fn refresh_workspace(
    repo_dir: &Path,
    repo_name: &str,
    default_branch: Option<&str>,
    verbose: bool,
) {
    match workspace::write(repo_dir, repo_name, default_branch, verbose) {
        Ok(WriteOutcome::Written(_)) => output::step_ok("workspace refreshed"),
        Ok(WriteOutcome::SkippedNoVsCode) => {}
        Ok(WriteOutcome::SkippedForeignFile(path)) => {
            output::step_note(&format!(
                "kept your existing {} (not generated by twig)",
                path.display()
            ));
        }
        Err(e) => output::step_note(&format!("could not write workspace: {e}")),
    }
}

/// The `twig vscode-config` command.
pub fn vscode_config(args: VscodeArgs) -> Result<()> {
    let verbose = args.verbose;
    let config = Config::load().context("loading configuration")?;
    let layout = Layout::new(&config.resolve_root(None));
    let cwd = std::env::current_dir().context("reading the current directory")?;
    let repo_root = workspace::find_repo_root(&cwd, layout.root(), verbose).ok_or_else(|| {
        anyhow!(
            "not inside an Twig repository under {}; run this from a repository directory or one of its worktrees",
            layout.root().display()
        )
    })?;
    let repo_name = repo_root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "workspace".to_string());

    match workspace::write(&repo_root, &repo_name, None, verbose)? {
        WriteOutcome::Written(path) => {
            println!("Wrote {}", output::display_path(&path));
        }
        WriteOutcome::SkippedNoVsCode => {
            println!("VS Code was not detected; no workspace file written.");
        }
        WriteOutcome::SkippedForeignFile(path) => {
            println!(
                "Kept your existing {} (it was not generated by twig).",
                output::display_path(&path)
            );
        }
    }
    Ok(())
}

/// The `twig config` command — show the resolved configuration.
pub fn config() -> Result<()> {
    let config = Config::load().context("loading configuration")?;
    let root = config.resolve_root(None);
    let layout = Layout::new(&root);
    match Config::path() {
        Some(path) if path.exists() => println!("Config file: {}", output::display_path(&path)),
        Some(path) => println!(
            "Config file: {} (not present; using defaults)",
            output::display_path(&path)
        ),
        None => println!("Config file: (no config directory available)"),
    }
    println!("root: {} -> {}", root, layout.root().display());
    Ok(())
}
