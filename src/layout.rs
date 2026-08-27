//! Mapping a [`GitRemote`] onto a canonical filesystem location.
//!
//! The rule is deterministic: `<root>/<host>/<namespace...>/<repository>`.
//! The root is resolved once (with a leading `~` expanded to the home
//! directory) and every derived path is built with `PathBuf` joins so values
//! containing spaces are handled correctly.

use std::path::{Path, PathBuf};

use crate::remote::GitRemote;

/// A resolved layout root plus the mapping helpers built on top of it.
#[derive(Debug, Clone)]
pub struct Layout {
    root: PathBuf,
}

impl Layout {
    /// The default root when nothing overrides it.
    pub const DEFAULT_ROOT: &'static str = "~/git";

    /// Resolve the root, expanding a leading `~`.
    ///
    /// Precedence is decided by the caller; this simply turns the chosen
    /// string into an absolute [`PathBuf`].
    pub fn new(root: &str) -> Layout {
        Layout {
            root: expand_tilde(root),
        }
    }

    /// The resolved root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `<root>/<host>/<namespace...>/<repository>`
    pub fn repo_dir(&self, remote: &GitRemote) -> PathBuf {
        let mut path = self.root.clone();
        path.push(&remote.host);
        for segment in &remote.namespace {
            path.push(segment);
        }
        path.push(&remote.repository);
        path
    }

    /// The canonical bare repository directory (`<repo_dir>/.git`).
    pub fn git_dir(&self, remote: &GitRemote) -> PathBuf {
        self.repo_dir(remote).join(".git")
    }

    /// The worktree directory for a branch (`<repo_dir>/<branch>`).
    pub fn worktree_dir(&self, remote: &GitRemote, branch: &str) -> PathBuf {
        self.repo_dir(remote).join(branch)
    }
}

/// Expand a leading `~` (or `~/…`) to the home directory. A `~` anywhere else
/// is left untouched.
fn expand_tilde(input: &str) -> PathBuf {
    if input == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    } else if let Some(rest) = input.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remote(host: &str, ns: &[&str], repo: &str) -> GitRemote {
        GitRemote {
            host: host.to_string(),
            namespace: ns.iter().map(|s| s.to_string()).collect(),
            repository: repo.to_string(),
        }
    }

    #[test]
    fn maps_github_repo() {
        let layout = Layout::new("/base");
        let r = remote("github.com", &["acme"], "widgets");
        assert_eq!(
            layout.repo_dir(&r),
            PathBuf::from("/base/github.com/acme/widgets")
        );
        assert_eq!(
            layout.git_dir(&r),
            PathBuf::from("/base/github.com/acme/widgets/.git")
        );
        assert_eq!(
            layout.worktree_dir(&r, "main"),
            PathBuf::from("/base/github.com/acme/widgets/main")
        );
    }

    #[test]
    fn maps_nested_gitlab_groups() {
        let layout = Layout::new("/base");
        let r = remote("gitlab.com", &["acme", "platform", "backend"], "widgets");
        assert_eq!(
            layout.repo_dir(&r),
            PathBuf::from("/base/gitlab.com/acme/platform/backend/widgets")
        );
    }

    #[test]
    fn root_with_spaces_is_preserved() {
        let layout = Layout::new("/my code/git repos");
        let r = remote("github.com", &["foo"], "bar");
        assert_eq!(
            layout.repo_dir(&r),
            PathBuf::from("/my code/git repos/github.com/foo/bar")
        );
    }

    #[test]
    fn tilde_expands_only_at_start() {
        if let Some(home) = dirs::home_dir() {
            assert_eq!(expand_tilde("~"), home);
            assert_eq!(expand_tilde("~/git"), home.join("git"));
        }
        // A tilde mid-path is a literal directory name.
        assert_eq!(expand_tilde("/opt/~backup"), PathBuf::from("/opt/~backup"));
    }
}
