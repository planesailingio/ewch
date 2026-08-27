//! Parsing Git remote URLs into a host / namespace / repository triple.
//!
//! We deliberately support only the common forms (HTTPS, `ssh://`, and the
//! SCP-like `user@host:path` syntax) rather than implementing a universal Git
//! URL parser. Anything else returns a useful error.

use crate::error::Error;

/// A parsed Git remote, reduced to the parts Ewch needs to map it onto the
/// filesystem.
///
/// `namespace` holds every path segment between the host and the repository
/// name, preserving nested groups (e.g. GitLab subgroups).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRemote {
    pub host: String,
    pub namespace: Vec<String>,
    pub repository: String,
}

impl GitRemote {
    /// Parse a remote URL in one of the supported forms.
    pub fn parse(input: &str) -> Result<GitRemote, Error> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(err(input, "empty input"));
        }

        let (host, path) = split_host_and_path(trimmed)
            .ok_or_else(|| err(input, "unsupported protocol or malformed URL"))?;

        if host.is_empty() {
            return Err(err(input, "missing host"));
        }

        let segments = normalise_path(path);
        if segments.len() < 2 {
            return Err(err(
                input,
                "expected at least a namespace and a repository (host/namespace/repo)",
            ));
        }

        // Reject anything that would let untrusted URL text escape the layout root.
        for seg in &segments {
            validate_component(seg).map_err(|why| err(input, why))?;
        }
        validate_component(host).map_err(|why| err(input, why))?;

        let (repo, ns) = segments
            .split_last()
            .expect("checked above: at least two segments");
        let repository = repo.to_string();
        let namespace = ns.iter().map(|s| s.to_string()).collect();

        Ok(GitRemote {
            host: host.to_string(),
            namespace,
            repository,
        })
    }

    /// A display slug such as `github.com/acme/widgets`.
    pub fn slug(&self) -> String {
        let mut parts = Vec::with_capacity(self.namespace.len() + 2);
        parts.push(self.host.as_str());
        parts.extend(self.namespace.iter().map(String::as_str));
        parts.push(self.repository.as_str());
        parts.join("/")
    }
}

fn err(input: &str, why: &str) -> Error {
    Error::Remote(format!("{input} ({why})"))
}

/// Split a remote URL into `(host, path)` without normalising the path yet.
///
/// Returns `None` for unsupported schemes.
fn split_host_and_path(url: &str) -> Option<(&str, &str)> {
    // scheme://[user@]host/path
    for scheme in ["ssh://", "https://", "http://", "git://"] {
        if let Some(rest) = url.strip_prefix(scheme) {
            let rest = strip_userinfo(rest);
            let (host, path) = rest.split_once('/')?;
            return Some((host, path));
        }
    }

    // Reject any other explicit scheme (e.g. ftp://) rather than misparsing it.
    if let Some((scheme, _)) = url.split_once("://") {
        let _ = scheme;
        return None;
    }

    // SCP-like: [user@]host:path — the colon must come before any slash.
    if let Some(colon) = url.find(':') {
        let before_colon = &url[..colon];
        if !before_colon.contains('/') {
            let host = strip_userinfo(before_colon);
            let path = &url[colon + 1..];
            return Some((host, path));
        }
    }

    None
}

/// Drop a leading `user@` from a host/authority component.
fn strip_userinfo(s: &str) -> &str {
    match s.split_once('@') {
        Some((_, after)) => after,
        None => s,
    }
}

/// Normalise a URL path into repository segments: strip leading/trailing
/// slashes, drop a single trailing `.git`, and split on `/`.
fn normalise_path(path: &str) -> Vec<&str> {
    let mut p = path.trim_matches('/');
    if let Some(stripped) = p.strip_suffix(".git") {
        p = stripped;
    }
    if p.is_empty() {
        return Vec::new();
    }
    p.split('/').collect()
}

/// Reject path components that could escape the layout root or are otherwise
/// unsafe as a filesystem name.
fn validate_component(seg: &str) -> Result<(), &'static str> {
    if seg.is_empty() {
        return Err("empty path segment");
    }
    if seg == "." || seg == ".." {
        return Err("path traversal segment");
    }
    if seg.contains('/') || seg.contains('\\') {
        return Err("path separator in segment");
    }
    if seg.contains('\0') {
        return Err("null byte in segment");
    }
    if seg.chars().any(char::is_control) {
        return Err("control character in segment");
    }
    // A leading dash would be parsed as an option by git or grove.
    if seg.starts_with('-') {
        return Err("segment may not start with '-'");
    }
    // Windows reserved device names (only meaningful on Windows).
    #[cfg(windows)]
    {
        let stem = seg.split('.').next().unwrap_or(seg).to_ascii_uppercase();
        const RESERVED: &[&str] = &[
            "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
            "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        ];
        if RESERVED.contains(&stem.as_str()) {
            return Err("reserved device name");
        }
    }
    Ok(())
}

/// Validate a Git branch name used as both a `grove add` argument and a path
/// component. Rejects traversal, separators, leading dashes, and control bytes.
pub fn validate_branch(branch: &str) -> Result<(), Error> {
    validate_component(branch)
        .map_err(|why| Error::Remote(format!("invalid branch {branch:?} ({why})")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(url: &str) -> GitRemote {
        GitRemote::parse(url).unwrap_or_else(|e| panic!("expected {url} to parse: {e}"))
    }

    fn triple(url: &str) -> (String, Vec<String>, String) {
        let r = parsed(url);
        (r.host, r.namespace, r.repository)
    }

    #[test]
    fn github_all_forms_map_the_same() {
        let expected = (
            "github.com".to_string(),
            vec!["foo".to_string()],
            "bar".to_string(),
        );
        for url in [
            "git@github.com:foo/bar.git",
            "git@github.com:foo/bar",
            "https://github.com/foo/bar.git",
            "https://github.com/foo/bar",
            "ssh://git@github.com/foo/bar.git",
        ] {
            assert_eq!(triple(url), expected, "for {url}");
            assert_eq!(parsed(url).slug(), "github.com/foo/bar", "slug for {url}");
        }
    }

    #[test]
    fn gitlab_nested_groups() {
        for url in [
            "git@gitlab.com:foo/bar/baz.git",
            "https://gitlab.com/foo/bar/baz.git",
        ] {
            assert_eq!(
                triple(url),
                (
                    "gitlab.com".to_string(),
                    vec!["foo".to_string(), "bar".to_string()],
                    "baz".to_string()
                ),
                "for {url}"
            );
            assert_eq!(parsed(url).slug(), "gitlab.com/foo/bar/baz");
        }
    }

    #[test]
    fn self_hosted_arbitrary_host() {
        let r = parsed("git@git.example.com:engineering/platform/api.git");
        assert_eq!(r.host, "git.example.com");
        assert_eq!(r.namespace, vec!["engineering", "platform"]);
        assert_eq!(r.repository, "api");
        assert_eq!(r.slug(), "git.example.com/engineering/platform/api");
    }

    #[test]
    fn trailing_slash_is_ignored() {
        assert_eq!(triple("git@github.com:foo/bar.git/").0, "github.com");
        assert_eq!(
            parsed("https://github.com/foo/bar/").slug(),
            "github.com/foo/bar"
        );
    }

    #[test]
    fn dot_git_stripped_only_once() {
        assert_eq!(
            parsed("git@github.com:foo/repo.git.git").repository,
            "repo.git"
        );
    }

    #[test]
    fn host_case_is_preserved() {
        assert_eq!(parsed("https://GitHub.com/foo/bar").host, "GitHub.com");
    }

    #[test]
    fn branch_validation_rejects_traversal_and_flags() {
        for bad in ["..", "../evil", "a/b", "-x", "--upload-pack", "with\0null"] {
            assert!(
                validate_branch(bad).is_err(),
                "expected {bad:?} to be rejected"
            );
        }
        assert!(validate_branch("main").is_ok());
        assert!(validate_branch("feature-x").is_ok());
        // A slash is not allowed in a worktree directory name.
        assert!(validate_branch("release/1.0").is_err());
    }

    #[test]
    fn errors_on_invalid_and_unsupported() {
        for bad in [
            "",
            "   ",
            "not-a-url",
            "ftp://github.com/foo/bar",
            "git@github.com:bar.git",                // missing namespace
            "git@github.com:",                       // missing repo
            "https://github.com/foo",                // missing repo
            "https:///foo/bar",                      // missing host
            "git@github.com:foo/../bar",             // traversal
            "https://github.com/foo//bar",           // empty segment
            "https://github.com/-oProxyCommand/bar", // leading-dash flag injection
            "https://-h/foo/bar",                    // leading-dash host
        ] {
            assert!(GitRemote::parse(bad).is_err(), "expected {bad:?} to error");
        }
    }
}
