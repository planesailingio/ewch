//! Human-friendly terminal output: the success summary and the dry-run block.
//!
//! Rendering lives here so the orchestrator stays focused on control flow. Paths
//! are shown with a leading `~` re-collapsed for readability, never for real
//! filesystem operations.

use std::path::Path;

/// Collapse a leading home-directory prefix to `~` for display only.
pub fn display_path(path: &Path) -> String {
    if let Some(home) = dirs::home_dir() {
        if let Ok(rest) = path.strip_prefix(&home) {
            if rest.as_os_str().is_empty() {
                return "~".to_string();
            }
            return format!("~/{}", rest.display());
        }
    }
    path.display().to_string()
}

/// Print the header shown before a clone summary.
pub fn header() {
    println!("\n  Ewch\n");
}

/// Print an aligned label/value row.
pub fn row(label: &str, value: &str) {
    println!("  {label:<12}{value}");
}

/// Print a completed-step tick.
pub fn step_ok(message: &str) {
    println!("  ✓ {message}");
}

/// Print a skipped/neutral step.
pub fn step_note(message: &str) {
    println!("  • {message}");
}

/// The dry-run block described in the spec.
pub fn dry_run(
    repository_input: &str,
    host: &str,
    namespace: &str,
    repository: &str,
    destination: &Path,
    default_branch: &str,
    worktree: &Path,
) {
    println!("\nRepository:\n  {repository_input}\n");
    println!("Host:\n  {host}\n");
    println!("Namespace:\n  {namespace}\n");
    println!("Repository:\n  {repository}\n");
    println!("Destination:\n  {}\n", display_path(destination));
    println!("Default branch:\n  {default_branch}\n");
    println!("Worktree:\n  {}", display_path(worktree));
}
