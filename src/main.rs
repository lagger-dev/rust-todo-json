use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "rust-todo-json")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Add {
        text: String,
        #[arg(short, long, default_value = "todo.json")]
        file: PathBuf,
    },
    List {
        #[arg(short, long, default_value = "todo.json")]
        file: PathBuf,
    },
}
#[derive(Serialize, Deserialize)]
struct Task {
    text: String,
}
fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Add { text, file } => {
            let mut tasks: Vec<Task> = fs::read_to_string(&file)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            tasks.push(Task { text });
            fs::write(file, serde_json::to_string_pretty(&tasks).unwrap()).unwrap();
        }
        Command::List { file } => {
            let data = fs::read_to_string(file).unwrap_or_else(|_| "[]".into());
            let tasks: Vec<Task> = serde_json::from_str(&data).unwrap_or_default();
            for (i, t) in tasks.iter().enumerate() {
                println!("{}. {}", i + 1, t.text)
            }
        }
    }
}
