mod anki;
mod commands;
mod obsidian;
mod utils;

use crate::commands::Cli;
use clap::Parser;

fn main() {
    dotenvy::dotenv().ok();
    match Cli::parse().run() {
        Ok(_) => {}
        Err(e) => {
            eprintln!("{}", e);
        }
    }
}
