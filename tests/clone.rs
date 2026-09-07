mod common;
use common::Env;
use predicates::prelude::*;

#[test]
fn clones_and_creates_worktree() {
    let env = Env::new();
    env.install_working_git();
    env.install_working_grove();

    env.twig()
        .args([
            "clone",
            "--root",
            env.root().to_str().unwrap(),
            "https://github.com/acme/widgets.git",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("repository cloned"))
        .stdout(predicate::str::contains("worktree created"))
        .stdout(predicate::str::contains("tracking origin/main"));

    let repo = env.root().join("github.com/acme/widgets");
    assert!(repo.join(".git").is_dir(), "bare .git dir exists");
    assert!(
        repo.join("main").join(".git").is_file(),
        "worktree pointer exists"
    );
    let calls = env.git_calls();
    assert!(
        calls.contains("branch --set-upstream-to=origin/main -- main"),
        "upstream tracking set for the default branch; git calls were:\n{calls}"
    );
}

#[test]
fn rerun_repairs_upstream_on_existing_repo() {
    let env = Env::new();
    env.install_working_git();
    env.install_working_grove();
    let args = [
        "clone",
        "--root",
        env.root().to_str().unwrap(),
        "https://github.com/acme/widgets.git",
    ];
    env.twig().args(args).assert().success();

    // Second run on a complete repo must still (re)apply tracking, so repos
    // cloned by older versions get repaired.
    env.twig()
        .args(args)
        .env("GIT_FAKE_REMOTE_URL", "https://github.com/acme/widgets.git")
        .assert()
        .success()
        .stdout(predicate::str::contains("already exists"))
        .stdout(predicate::str::contains("tracking origin/main"));
}

#[test]
fn idempotent_rerun_reports_already_exists() {
    let env = Env::new();
    env.install_working_git();
    env.install_working_grove();
    let args = [
        "clone",
        "--root",
        env.root().to_str().unwrap(),
        "https://github.com/acme/widgets.git",
    ];
    env.twig().args(args).assert().success();

    // Second run: fake git must report the matching remote so it's recognised.
    env.twig()
        .args(args)
        .env("GIT_FAKE_REMOTE_URL", "https://github.com/acme/widgets.git")
        .assert()
        .success()
        .stdout(predicate::str::contains("already exists"));
}
