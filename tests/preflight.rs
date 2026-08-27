mod common;
use common::Env;
use predicates::prelude::*;

#[test]
fn missing_grove_fails_before_mutation() {
    let env = Env::new();
    env.install_working_git(); // git present in fake bin, grove absent

    env.ewch()
        .args([
            "clone",
            "--root",
            env.root().to_str().unwrap(),
            "https://github.com/acme/widgets.git",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("requires Grove"));

    assert!(!env.root().join("github.com").exists(), "no dirs created");
}

#[test]
fn missing_git_fails_before_mutation() {
    let env = Env::new();
    env.install_working_grove(); // grove present in fake bin, git absent
                                 // PATH is isolated to the fake bin + /usr/bin:/bin, and /usr/bin has a
                                 // real git, so tighten this test to a bin-only PATH with no system git.
    env.ewch()
        .env("PATH", env.bin.to_str().unwrap())
        .args([
            "clone",
            "--root",
            env.root().to_str().unwrap(),
            "https://github.com/acme/widgets.git",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("requires Git"));

    assert!(!env.root().join("github.com").exists(), "no dirs created");
}
