//! Command-line tool for checking school data and previewing API output.

use std::{
    io::IsTerminal,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use timing_data::{Dataset, LoadError, json};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check every school listed in a data directory.
    Check {
        /// Directory containing directory.json.
        #[arg(default_value = "data")]
        dir: PathBuf,
    },
    /// Write the JSON the API serves for each school, for inspection.
    Build {
        /// Directory containing directory.json.
        #[arg(default_value = "data")]
        dir: PathBuf,
        /// Output directory; replaced if it exists.
        #[arg(short, long, default_value = "out")]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let (dir, out) = match &cli.command {
        Command::Check { dir } => (dir, None),
        Command::Build { dir, out } => (dir, Some(out)),
    };

    let dataset = match Dataset::load(dir) {
        Ok(dataset) => dataset,
        Err(error) => {
            report(&error);
            return ExitCode::FAILURE;
        }
    };

    match out {
        None => println!("{} schools ok", dataset.schools.len()),
        Some(out) => {
            if let Err(error) = write_json(&dataset, out) {
                eprintln!("error: could not write {}: {error}", out.display());
                return ExitCode::FAILURE;
            }
            println!(
                "wrote {} schools to {}",
                dataset.schools.len(),
                out.display()
            );
        }
    }
    ExitCode::SUCCESS
}

fn report(error: &LoadError) {
    if let LoadError::Invalid(diagnostics) = error {
        let color = std::io::stderr().is_terminal();
        for diagnostic in diagnostics {
            eprintln!("{}", diagnostic.render(color));
        }
        eprintln!("{} school(s) have errors", diagnostics.len());
    } else {
        eprintln!("error: {error}");
    }
}

/// Writes `{out}/{id}/school.json`, `schedule.json`, `periods.json`, and
/// `{out}/schools.json`.
fn write_json(dataset: &Dataset, out: &Path) -> std::io::Result<()> {
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::create_dir_all(out)?;
    std::fs::write(
        out.join("schools.json"),
        json::schools_json(&dataset.schools),
    )?;

    for school in &dataset.schools {
        let dir = out.join(&school.id);
        std::fs::create_dir(&dir)?;
        std::fs::write(dir.join("school.json"), json::school_json(&school.data))?;
        std::fs::write(dir.join("schedule.json"), json::schedule_json(&school.data))?;
        std::fs::write(dir.join("periods.json"), json::periods_json(&school.data))?;
    }
    Ok(())
}
