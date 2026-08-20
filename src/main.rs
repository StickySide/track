use anyhow::Result;
use clap::{Parser, Subcommand};
use std::fs;
use std::process;
use track::Habits;
use track::TrackError;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Add { habit: String },
    Remove { habit: String },
    Complete { habit: String },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

<<<<<<< HEAD
fn run() -> Result<(), TrackError> {
=======
fn run() -> Result<()> {
>>>>>>> anyhow
    let cli = Cli::parse();

    // Try to read data
    let data = fs::read_to_string("data.json");

    // Load habits or create new
    let mut habits = match data {
        Ok(x) => serde_json::from_str(&x)?,
        Err(error) => match error.kind() {
            std::io::ErrorKind::NotFound => {
                eprintln!("Habits file not found: {error}, creating new file");
                Habits::new()
            }
<<<<<<< HEAD
            _ => return Err(TrackError::IOError(error)),
=======
            _ => return Err(error.into()),
>>>>>>> anyhow
        },
    };

    // Parse args
    match cli.command {
        Some(Commands::Add { habit }) => habits.add(habit),
        Some(Commands::Remove { habit }) => habits.remove(habit)?,
        Some(Commands::Complete { habit }) => habits.complete(habit)?,
        None => {}
    }

    habits.list();

    // Serialize and save data
    let serialized_data = serde_json::to_string(&habits)?;
    fs::write("data.json", &serialized_data)?;

    Ok(())
}
