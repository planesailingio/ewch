//! Ewch — an opinionated Git repository bootstrapper.

mod app;
mod cli;
mod config;
mod error;
mod git;
mod grove;
mod layout;
mod output;
mod process;
mod remote;
mod workspace;

use clap::Parser;

use cli::{Cli, Command};

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Clone(args) => app::clone(args),
        Command::VscodeConfig(args) => app::vscode_config(args),
        Command::Config => app::config(),
        Command::Version => {
            println!("ewch {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    };

    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            print_error(&err);
            std::process::ExitCode::FAILURE
        }
    }
}

/// Render an error and its cause chain in a readable form.
fn print_error(err: &anyhow::Error) {
    eprintln!("error: {err}");
    let mut source = err.source();
    while let Some(cause) = source {
        eprintln!("  {cause}");
        source = cause.source();
    }
}
