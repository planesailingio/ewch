//! Application-level error types.
//!
//! Library-style errors use [`thiserror`]; the binary wraps them with
//! [`anyhow`] context at the top level (see `main.rs`).

use std::path::PathBuf;

/// The error type returned throughout Twig.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// The remote URL could not be parsed or is unsupported.
    #[error("unsupported or unparseable remote URL: {0}")]
    Remote(String),

    /// `git` was not found on `PATH`.
    #[error("Twig requires Git.\n\nInstall Git: https://git-scm.com/downloads")]
    GitMissing,

    /// `grove` was not found on `PATH`.
    #[error(
        "Twig requires Grove to create Git workspaces.\n\n\
         Install Grove: https://github.com/captainsafia/grove"
    )]
    GroveMissing,

    /// The destination exists but is not the requested repository.
    #[error("destination already exists and does not appear to be the requested repository:\n  {}", .0.display())]
    UnrelatedDestination(PathBuf),

    /// A `git` invocation exited unsuccessfully.
    #[error("git {status}:\n{stderr}")]
    Git { status: String, stderr: String },

    /// A `grove` invocation exited unsuccessfully.
    #[error("grove {status}:\n{stderr}")]
    Grove { status: String, stderr: String },

    /// The remote's default branch could not be determined.
    #[error("could not determine the remote default branch for {0}")]
    DefaultBranch(String),

    /// The configured layout root is not an absolute path.
    #[error("layout root must be an absolute path (or start with '~'): {0}")]
    RelativeRoot(String),

    /// A worktree was created but its Git linkage does not resolve.
    #[error("worktree created at {} but its Git linkage is broken", .0.display())]
    WorktreeLinkage(PathBuf),

    /// An I/O error.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// A configuration parse error.
    #[error("invalid configuration: {0}")]
    Config(#[from] toml::de::Error),
}

/// Convenience alias for `Result<T, Error>`.
pub type Result<T> = std::result::Result<T, Error>;
