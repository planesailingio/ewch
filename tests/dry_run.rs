mod common;
use common::Env;
use predicates::prelude::*;

#[test]
fn dry_run_changes_nothing() {
    let env = Env::new();
    env.install_working_git();
    env.install_working_grove();

    env.ewch()
        .args([
            "clone",
            "--dry-run",
            "--root",
            env.root().to_str().unwrap(),
            "git@github.com:acme/widgets.git",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Destination:"))
        .stdout(predicate::str::contains("github.com/acme/widgets"));

    assert!(
        !env.root().join("github.com").exists(),
        "dry-run must not create any directories"
    );
}
