//! Real end-to-end test against live GitHub + the installed Grove.
//! Ignored by default (network + real tooling). Run with:
//!   cargo test --test network_grove -- --ignored

mod common;
use common::Env;

#[test]
#[ignore = "requires network access and a real grove/git install"]
fn real_clone_creates_linked_worktree() {
    let env = Env::new();
    // Use the real system PATH for this one (no fakes installed).
    let mut cmd = assert_cmd::Command::cargo_bin("ewch").unwrap();
    cmd.env("HOME", &env.home).env_remove("EWCH_ROOT");

    cmd.args([
        "clone",
        "--root",
        env.root().to_str().unwrap(),
        "https://github.com/octocat/Hello-World.git",
    ])
    .assert()
    .success();

    let repo = env.root().join("github.com/octocat/Hello-World");
    assert!(repo.join(".git").is_dir());
    let worktree = repo.join("master");
    assert!(worktree.join(".git").is_file());

    // Linkage must resolve back under <repo>/.git.
    let out = std::process::Command::new("git")
        .args(["-C", worktree.to_str().unwrap(), "rev-parse", "--git-dir"])
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "safe.bareRepository")
        .env("GIT_CONFIG_VALUE_0", "all")
        .output()
        .unwrap();
    let git_dir = String::from_utf8_lossy(&out.stdout);
    assert!(
        git_dir.contains(".git/worktrees/master"),
        "worktree links into the bare repo: {git_dir}"
    );
}
