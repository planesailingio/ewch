mod common;
use common::Env;
use predicates::prelude::*;

#[test]
fn unrelated_directory_is_refused_and_untouched() {
    let env = Env::new();
    env.install_working_git();
    env.install_working_grove();

    let repo = env.root().join("github.com/acme/widgets");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("keep.txt"), "user data").unwrap();

    env.ewch()
        .args([
            "clone",
            "--root",
            env.root().to_str().unwrap(),
            "https://github.com/acme/widgets.git",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "does not appear to be the requested repository",
        ));

    assert!(
        repo.join("keep.txt").exists(),
        "user data must be untouched"
    );
}
