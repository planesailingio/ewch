# Twig

<div align="center">
  <img src="https://img.shields.io/badge/rust-1.82%2B-orange?logo=rust" alt="Rust 1.82+" />
  <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License" />
</div>

## The TL;DR

Git gives you one branch checked out at a time. Switching means stashing whatever you're halfway through, waiting for a rebuild, and losing your place. Git already has a fix for this called a *worktree*: several branches checked out at once, each in its own folder, all sharing a single clone. Setting them up by hand is fiddly enough that most people never bother.

Twig does the bothering for you, and it does two things.

1. It picks the folder, derived from the remote URL. `git@github.com:acme/widgets.git` always lands at `~/git/github.com/acme/widgets`, so there's no more hunting through `~/src`, `~/code`, and `~/projects`.
2. It sets up the worktrees (think multiple local branches), so `main` and `feature-x` can be open in separate folders at the same time. No stashing, no rebuilding after every switch and importantly no cloning the same repo multiple times - saving disk space too!

```bash
twig clone git@github.com:acme/widgets.git
# → ~/git/github.com/acme/widgets/main, ready to work in
```

A tiny, opinionated CLI that turns a Git remote into a predictable filesystem layout and sets up a clean worktree workflow with [Grove](https://github.com/captainsafia/grove).

It removes the mental overhead of “where did I clone that repo?” and replaces it with a single, repeatable convention: the remote URL is the path.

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

## Why Twig?

Most developers end up with repos scattered across `~/src`, `~/code`, `~/projects`, and a few abandoned folders they vaguely remember. Over time, that becomes work, not tooling.

The name is the layout: the bare clone is the trunk, and each worktree is a twig growing off it. One remote, one location, multiple workspaces.

Twig gives every repository a home that is derived from the remote itself, so the repository structure becomes predictable and searchable by default.

| Remote                                                 | Local path                                       |
| ------------------------------------------------------ | ------------------------------------------------ |
| `git@github.com:acme/widgets.git`                      | `~/git/github.com/acme/widgets`                  |
| `https://gitlab.com/acme/platform/backend/widgets.git` | `~/git/gitlab.com/acme/platform/backend/widgets` |
| `git@git.example.com:engineering/platform/api.git`     | `~/git/git.example.com/engineering/platform/api` |


## Features

- Predictable repository layout based on the remote URL
- Bare canonical clone stored at the repository root
- Default branch checked out as a worktree, tracking `origin/<branch>`, for immediate use
- Nested namespace support for GitLab subgroups and self-hosted Git
- Safe handling of existing repos and worktrees
- Dry-run mode for previewing the intended destination
- VS Code workspace generation for repository-wide worktree navigation
- Straightforward configuration via `--root`, `TWIG_ROOT`, or config file

## Install

### Homebrew

```bash
brew install planesailingio/tools/twig
```

### From source

```bash
git clone https://github.com/planesailingio/twig.git
cd twig
cargo install --path .
```

Twig shells out to `git` and `grove`, so both need to be on your `PATH`. Install Grove from <https://github.com/captainsafia/grove>.

## Quick start

```bash
twig clone git@github.com:acme/widgets.git
```

```text
  Repository  github.com/acme/widgets
  Location    ~/git/github.com/acme/widgets
  Branch      main

  ✓ repository cloned
  ✓ worktree created
  ✓ tracking origin/main

  ~/git/github.com/acme/widgets/main
```

Preview without making filesystem changes:

```bash
twig clone --dry-run git@github.com:acme/widgets.git
```

## Repository layout

Twig stores the canonical bare repository and the default branch worktree in a layout that matches the remote source:

```text
~/git/<host>/<namespace...>/<repository>/
├── .git/                 # canonical bare repository
└── <default-branch>/     # worktree for the remote's default branch
```

This preserves nested groups naturally:

```text
~/git/gitlab.com/acme/platform/backend/widgets/
├── .git/
└── main/
```

Arbitrary and self-hosted hosts work without additional configuration; the host becomes the top-level directory.

## Supported URL formats

Twig accepts the common SSH and HTTPS forms:

```text
git@github.com:owner/repo.git
git@gitlab.com:group/subgroup/repo.git
ssh://git@github.com/owner/repo.git
https://github.com/owner/repo.git
https://gitlab.com/group/subgroup/repo.git
```

Normalization removes a trailing `.git`, trailing slashes, and any username while preserving the host and nested namespaces. Unsupported forms fail clearly rather than guessing the wrong destination.

## Configuration

Twig works with no configuration at all. The default root is `~/git`.

To change it, create a config file at `<config-dir>/twig/config.toml` (for example `~/.config/twig/config.toml` on Linux):

```toml
root = "~/git"
```

Precedence is highest first:

1. `--root`
2. `TWIG_ROOT`
3. config file
4. built-in default

> The config format is TOML. Earlier design notes mentioned YAML, but the shipped behavior is TOML.

## CLI reference

```text
twig clone <repository>     Clone into the canonical layout and create a worktree
twig vscode-config          Generate or refresh the VS Code workspace file
twig config                 Show the resolved configuration
twig version                Print the version
twig help                   Show help
```

`clone` options:

```text
--root <path>     Override the layout root
--branch <name>   Use this branch instead of the remote default
--dry-run         Show the intended operation without changing anything
--verbose         Print the exact commands being run
```

## VS Code workspaces

When VS Code is detected, `twig clone` and `twig vscode-config` write a generated `default.code-workspace` at the repository root. It lists each checked-out worktree as a folder named `<repo>: <branch>`.

The file is marked as generated so Twig will not overwrite a workspace file you wrote yourself.

`twig vscode-config` works whether you run it from the repository root, from inside a worktree, or from a parent directory.

## Twig + Grove

Twig handles the front door. Grove handles the house.

Twig decides where a repository belongs. Grove decides how its worktrees are managed. Twig performs the bare clone into the canonical location, then delegates the worktree work to Grove instead of reimplementing its own worktree abstraction.

That separation keeps Twig opinionated about filesystem layout while leaving worktree operations to the tool that already does them well.

## Safety

Twig is intentionally conservative. It never deletes an existing repository, overwrites a worktree, or executes shell-interpreted commands. If the destination already exists and is not the same repository, Twig stops early and leaves your data untouched.

## Platform support

macOS and Linux are the primary targets. Windows is best-effort; the path handling is standard, but Grove availability may vary.

## Contributing

Issues and pull requests are welcome. Before submitting:

```bash
make lint   # fmt --check + clippy -D warnings
make test
```

The minimum supported Rust version is 1.82.

## License

This project is licensed under the [MIT License](LICENSE).
