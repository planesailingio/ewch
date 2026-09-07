//! Shared test scaffolding: a temp environment with fake `git` and `grove`
//! executables on `PATH`, so integration tests are hermetic (no network, no
//! real Git/Grove).

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

pub struct Env {
    pub dir: TempDir,
    pub bin: PathBuf,
    pub root: PathBuf,
    pub home: PathBuf,
}

impl Env {
    pub fn new() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        let root = dir.path().join("root");
        let home = dir.path().join("home");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        Env {
            dir,
            bin,
            root,
            home,
        }
    }

    /// Install a fake executable from a shell script body.
    pub fn fake(&self, name: &str, body: &str) {
        let path = self.bin.join(name);
        let script = format!("#!/bin/sh\n{body}\n");
        std::fs::write(&path, script).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    /// A fake `git` covering exactly the calls Twig makes, keyed off argv shape.
    pub fn install_working_git(&self) {
        self.fake("git", FAKE_GIT);
    }

    /// A fake `grove` that creates the worktree dir with a `.git` pointer file.
    pub fn install_working_grove(&self) {
        self.fake("grove", FAKE_GROVE);
    }

    /// Build a `Command` for the twig binary with the fake PATH and temp HOME.
    pub fn twig(&self) -> Command {
        let mut cmd = Command::cargo_bin("twig").unwrap();
        // Isolate PATH to the fake bin dir plus a minimal system path (needed so
        // the shell interpreter for the fake scripts is found). This prevents a
        // real git/grove on the developer's PATH from leaking into the test.
        let path = format!("{}:/usr/bin:/bin", self.bin.display());
        cmd.env("PATH", path)
            .env("HOME", &self.home)
            .env("GIT_FAKE_LOG", self.git_log())
            .env_remove("TWIG_ROOT");
        cmd
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Path of the file where the fake git appends one line per invocation.
    pub fn git_log(&self) -> PathBuf {
        self.dir.path().join("git.log")
    }

    /// Every fake-git invocation so far, one argv per line.
    pub fn git_calls(&self) -> String {
        std::fs::read_to_string(self.git_log()).unwrap_or_default()
    }
}

/// Fake git. Recognises: `--version`, `ls-remote`, `clone`, the `--git-dir`
/// subcommands (`rev-parse --is-bare-repository`, `config`, `fetch`,
/// `branch`, `worktree`), and `-C <wt> rev-parse --git-dir`. Appends each
/// argv to `$GIT_FAKE_LOG` so tests can assert which commands ran.
const FAKE_GIT: &str = r#"
[ -n "$GIT_FAKE_LOG" ] && echo "$*" >> "$GIT_FAKE_LOG"

case "$1" in
  --version) echo "git version 2.49.0-fake"; exit 0 ;;
esac

# ls-remote anywhere in argv
for a in "$@"; do
  if [ "$a" = "ls-remote" ]; then
    printf 'ref: refs/heads/main\tHEAD\n'
    exit 0
  fi
done

# clone --bare --quiet <url> <dest>
for a in "$@"; do
  if [ "$a" = "clone" ]; then
    eval dest=\${$#}
    mkdir -p "$dest"
    printf 'bare\n' > "$dest/.is-bare"
    exit 0
  fi
done

# -C <wt> rev-parse --git-dir  (linkage check): echo sibling .git
if [ "$1" = "-C" ]; then
  wt="$2"
  echo "$(dirname "$wt")/.git"
  exit 0
fi

# --git-dir <dir> <sub> ...
if [ "$1" = "--git-dir" ]; then
  gd="$2"; sub="$3"
  case "$sub" in
    rev-parse) echo "true"; exit 0 ;;
    config)
      case "$*" in
        *--get*remote.origin.url*)
          if [ -n "$GIT_FAKE_REMOTE_URL" ]; then echo "$GIT_FAKE_REMOTE_URL"; exit 0; else exit 1; fi ;;
        *) exit 0 ;;
      esac ;;
    fetch) exit 0 ;;
    branch) exit 0 ;;
    worktree) exit 0 ;;
  esac
fi
exit 0
"#;

const FAKE_GROVE: &str = r#"
case "$1" in
  --version) echo "grove 2.1.0-fake"; exit 0 ;;
  add)
    shift
    # skip a leading -- terminator
    [ "$1" = "--" ] && shift
    branch="$1"
    mkdir -p "$branch"
    echo "gitdir: $(pwd)/.git/worktrees/$branch" > "$branch/.git"
    echo "Created worktree: $branch"
    exit 0 ;;
esac
exit 0
"#;
