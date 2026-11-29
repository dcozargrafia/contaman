//! Fills the development database with sample data (`pnpm dev:seed`, S2).
//!
//! Usage: `seed [--dir <path>] [--force]`
//!
//! Without `--dir` it seeds the data directory of the development build
//! (`com.contaman.app.dev`), never the installed app's. A relative `--dir` counts from the
//! current directory, and a path with a `..` component is refused. `--force` replaces the
//! development data it finds; without it, a database that already has data is left alone. The
//! real data directory is refused in any case.

use std::path::PathBuf;
use std::process::ExitCode;

use contaman_core::{SeedError, dev_data_dir, seed};

const USAGE: &str = "usage: pnpm dev:seed [--dir <path>] [--force]";

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(Some(args)) => args,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    match run(args) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

struct Args {
    dir: Option<PathBuf>,
    force: bool,
}

/// Reads the arguments; `Ok(None)` asks for the usage text.
fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Option<Args>, String> {
    let mut parsed = Args {
        dir: None,
        force: false,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => {
                parsed.dir = Some(args.next().ok_or("--dir needs a path")?.into());
            }
            "--force" => parsed.force = true,
            "-h" | "--help" => return Ok(None),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    Ok(Some(parsed))
}

fn run(args: Args) -> Result<String, String> {
    let dir = match &args.dir {
        Some(dir) => dir.clone(),
        None => dev_data_dir().map_err(|err| format!("{err}\n{USAGE}"))?,
    };
    // The local date, like the app's daily backup and its current month.
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let seeded = seed(&dir, &today, args.force).map_err(|err| match err {
        SeedError::ExistingData => format!("{err} (in {})", dir.display()),
        other => other.to_string(),
    })?;
    let replaced = if args.force {
        "\nThe previous development data was replaced."
    } else {
        ""
    };
    Ok(format!(
        "Seeded {} accounts, {} categories and {} movements into {} ({}).{replaced}\nRun `pnpm dev:app` to see them.",
        seeded.accounts,
        seeded.categories,
        seeded.movements,
        seeded.database.display(),
        today
    ))
}
