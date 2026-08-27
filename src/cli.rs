//! CLI argument definitions.

use clap::{Parser, Subcommand};

/// Ewch — give a repository a predictable home and a Grove worktree setup.
#[derive(Debug, Parser)]
#[command(name = "ewch", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Clone a repository into its canonical location and set up a worktree.
    Clone(CloneArgs),

    /// Generate or refresh the VS Code workspace for the current repository.
    VscodeConfig(VscodeArgs),

    /// Show the resolved configuration and its file path.
    Config,

    /// Print the version.
    Version,
}

#[derive(Debug, clap::Args)]
pub struct CloneArgs {
    /// The repository remote URL (SSH or HTTPS).
    pub repository: String,

    /// Override the layout root (default: `~/git` or configuration).
    #[arg(long)]
    pub root: Option<String>,

    /// Use this branch for the worktree instead of the remote default.
    #[arg(long)]
    pub branch: Option<String>,

    /// Show what would happen without changing anything.
    #[arg(long)]
    pub dry_run: bool,

    /// Print the exact commands being run.
    #[arg(long, short)]
    pub verbose: bool,
}

#[derive(Debug, clap::Args)]
pub struct VscodeArgs {
    /// Print the exact commands being run.
    #[arg(long, short)]
    pub verbose: bool,
}
