# Ewch

> **Ewch!** Your repositories know where they belong.

A tiny, opinionated CLI for cloning Git repositories into a predictable
directory structure and setting them up as Git worktrees with
[Grove](https://github.com/captainsafia/grove).

```text
~/git/
├── github.com/
│   ├── acme/
│   │   └── widgets/
│   │       ├── .git/
│   │       ├── main/
│   │       └── feature-awesome/
│   └── hashicorp/
│       └── terraform/
└── gitlab.com/
    └── acme/
        └── platform/
            └── api/
                ├── .git/
                └── main/
```

**Your remote URL becomes your filesystem location.**

## Why Ewch?

Because sometimes a repository just needs to know where it lives.

"Ewch!" is Welsh for "Go!" — the imperative of *mynd*. And that's the whole job.

Give it a repository:

```bash
ewch clone git@github.com:acme/widgets.git
```

Ewch works out where it belongs, gets it there, and puts the default branch in
its own worktree:

```text
~/git/github.com/acme/widgets/
├── .git/          # the canonical (bare) repository
└── main/          # the default branch, as a worktree
```

No repository archaeology. No remembering where you cloned something six months
ago. No `~/src`, `~/code`, `~/projects`, `~/stuff`, and `~/stuff2`.

One remote. One location. One workspace. Go.

## The problem

You clone repositories all day and they end up scattered. Two checkouts of the
same repo live in different folders with different names. Finding anything means
remembering a decision you made months ago.

Ewch removes the decision. The remote URL *is* the path:

| Remote | Location |
| --- | --- |
| `git@github.com:acme/widgets.git` | `~/git/github.com/acme/widgets` |
| `https://gitlab.com/acme/platform/backend/widgets.git` | `~/git/gitlab.com/acme/platform/backend/widgets` |
| `git@git.example.com:engineering/platform/api.git` | `~/git/git.example.com/engineering/platform/api` |

## Installation

With Homebrew (via the Plane Sailing tap):

```bash
brew install planesailingio/tools/ewch
```

With Cargo:

```bash
cargo install ewch
```

From source:

```bash
git clone https://github.com/planesailingio/ewch.git
cd ewch
cargo install --path .
```

Ewch shells out to `git` and `grove`, so both need to be on your `PATH`. Install
Grove from <https://github.com/captainsafia/grove>.

## Quick start

```bash
ewch clone git@github.com:acme/widgets.git
```

```text
  Ewch

  Repository  github.com/acme/widgets
  Location    ~/git/github.com/acme/widgets
  Branch      main

  ✓ repository cloned
  ✓ worktree created

  ~/git/github.com/acme/widgets/main
```

Preview without touching the disk:

```bash
ewch clone --dry-run git@github.com:acme/widgets.git
```

## Repository layout

```text
~/git/<host>/<namespace...>/<repository>/
├── .git/                 # canonical bare repository
└── <default-branch>/     # worktree for the remote's default branch
```

The namespace preserves nested groups, so GitLab subgroups map naturally:

```text
~/git/gitlab.com/acme/platform/backend/widgets/
├── .git/
└── main/
```

Arbitrary and self-hosted hosts work without configuration — the host name
becomes the top-level directory.

## Supported URL formats

Both SSH and HTTPS:

```text
git@github.com:owner/repo.git
git@gitlab.com:group/subgroup/repo.git
ssh://git@github.com/owner/repo.git
https://github.com/owner/repo.git
https://gitlab.com/group/subgroup/repo.git
```

Normalisation drops a trailing `.git`, trailing slashes, and the username, while
preserving the host and nested namespaces. Unsupported forms produce a clear
error rather than a wrong guess.

## Configuration

Ewch is happy with no configuration at all. The default root is `~/git`.

To change it, create `<config-dir>/ewch/config.toml` (for example
`~/.config/ewch/config.toml` on Linux):

```toml
root = "~/git"
```

Precedence, highest first: `--root`, the `EWCH_ROOT` environment variable, the
config file, then the built-in default.

> Note: the configuration format is TOML. (An earlier draft of the design notes
> mentioned YAML; the examples were always TOML, and TOML is what shipped.)

## CLI reference

```text
ewch clone <repository>     Clone into the canonical location and set up a worktree
ewch vscode-config          Generate or refresh the VS Code workspace file
ewch config                 Show the resolved configuration
ewch version                Print the version
ewch help                   Show help
```

`clone` options:

```text
--root <path>     Override the layout root
--branch <name>   Use this branch instead of the remote default
--dry-run         Show the intended operation without changing anything
--verbose         Print the exact commands being run
```

### VS Code workspaces

When VS Code is detected, `ewch clone` (and `ewch vscode-config`) writes a
`default.code-workspace` at the repository root. It lists every checked-out
worktree as a folder, named `<repo>: <branch>`. The file is marked as generated;
Ewch will not overwrite a `default.code-workspace` you wrote yourself.

`ewch vscode-config` works whether you run it from the repository root, from
inside one of its worktrees, or from a parent directory.

## Ewch + Grove

Ewch handles the front door. Grove handles the house.

Ewch decides **where a repository lives**. Grove decides **how its worktrees
work**. Ewch does the bare clone into the canonical location, then delegates the
worktree to Grove rather than reimplementing another worktree abstraction.

Grove already provides the worktree-oriented workflow — add, list, prune,
switch. Ewch adds the opinionated remote-to-filesystem convention on top.

## Safety

Ewch mutates the filesystem, so it favours safety over cleverness. It never
deletes an existing repository, overwrites a worktree, or runs shell-interpreted
commands. If the destination exists and isn't the repository you asked for, Ewch
stops and tells you, leaving your data untouched.

## Platform support

macOS and Linux are the primary targets. On Windows the standard path handling
applies, but Grove itself may not be available; treat Windows support as
best-effort until Grove confirms it.

## Contributing

Issues and pull requests are welcome. Before submitting:

```bash
make lint   # fmt --check + clippy -D warnings
make test
```

The minimum supported Rust version is **1.82**.

## License

MIT. See [LICENSE](LICENSE).
