mod common;
use common::Env;
use predicates::prelude::*;

// VS Code presence is environment-dependent. These tests assert the command
// runs and produces a coherent result in either state.
#[test]
fn vscode_config_reports_outcome_from_repo_root() {
    let env = Env::new();
    // The repo must live under the layout root (default ~/git, i.e. HOME/git)
    // so the bounded find_repo_root walk reaches it.
    let repo = env.home.join("git/github.com/acme/widgets");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::create_dir_all(repo.join("main")).unwrap();
    std::fs::write(repo.join("main").join(".git"), "gitdir: x").unwrap();
    // Fake git so is_bare() returns true for the .git dir.
    env.install_working_git();

    let assert = env
        .twig()
        .current_dir(&repo)
        .args(["vscode-config"])
        .assert()
        .success();
    // Either it wrote the workspace, or it clearly reported VS Code absent.
    assert.stdout(
        predicate::str::contains("default.code-workspace")
            .or(predicate::str::contains("VS Code was not detected")),
    );
}
