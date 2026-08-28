//! A single, small subprocess abstraction.
//!
//! Everything Twig runs externally goes through [`run`]. It never uses a shell,
//! passes arguments directly, captures stdout/stderr, and preserves the exit
//! status. It is also the one place that injects the `safe.bareRepository=all`
//! Git setting (see [`with_git_config`]) so bare-repo operations work even when
//! the user's global config sets `safe.bareRepository=explicit`.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

/// The captured result of a subprocess.
pub struct Output {
    /// Whether the process exited with status 0.
    pub success: bool,
    /// A human-readable status such as `exited with status 128` or
    /// `terminated by signal`.
    pub status: String,
    pub stdout: String,
    pub stderr: String,
}

/// Run a program with the given arguments.
///
/// `cwd` sets the working directory when provided. Verbose mode echoes the
/// exact command to stderr before running it.
pub fn run<I, S>(
    program: &str,
    args: I,
    cwd: Option<&Path>,
    verbose: bool,
) -> std::io::Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = Command::new(program);
    let collected: Vec<S> = args.into_iter().collect();
    command.args(&collected);
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    with_git_config(&mut command);

    if verbose {
        let rendered: Vec<String> = collected
            .iter()
            .map(|a| a.as_ref().to_string_lossy().into_owned())
            .collect();
        eprintln!("+ {program} {}", rendered.join(" "));
    }

    let output = command.output()?;
    Ok(Output {
        success: output.status.success(),
        status: render_status(&output.status),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// Check whether a program is invocable (used for preflight). Returns `Ok(true)`
/// if `program --version` runs, `Ok(false)` if the program is not found, and an
/// error for any other I/O failure.
pub fn is_available(program: &str) -> std::io::Result<bool> {
    let mut command = Command::new(program);
    command.arg("--version");
    with_git_config(&mut command);
    match command.output() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Inject `safe.bareRepository=all` for the child process only, appending to any
/// `GIT_CONFIG_*` the user already set rather than clobbering it.
fn with_git_config(command: &mut Command) {
    // If the user set GIT_CONFIG_COUNT, append after their entries. A present
    // but unparseable value would be unsafe to treat as 0 (that would overwrite
    // their slot 0), so fall back to a high slot index that cannot collide.
    let index = match std::env::var("GIT_CONFIG_COUNT") {
        Ok(v) if v.trim().is_empty() => 0,
        Ok(v) => v.trim().parse().unwrap_or(1_000_000),
        Err(_) => 0,
    };
    let existing = index;
    command.env("GIT_CONFIG_COUNT", (existing + 1).to_string());
    command.env(format!("GIT_CONFIG_KEY_{index}"), "safe.bareRepository");
    command.env(format!("GIT_CONFIG_VALUE_{index}"), "all");
}

/// Render an exit status, handling signal termination (where `code()` is `None`).
fn render_status(status: &std::process::ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exited with status {code}"),
        None => "terminated by signal".to_string(),
    }
}
