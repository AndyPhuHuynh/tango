mod anki;
mod sync;

use crate::commands::anki::AnkiCommand;
use crate::commands::sync::SyncCommand;
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// View subcommands related to Anki
    Anki(AnkiCommand),

    /// Sync vocabulary between Anki and Obsidian
    Sync(SyncCommand),
}

impl Cli {
    pub fn run(&self) -> Result<()> {
        match &self.command {
            Command::Anki(anki_cmd) => anki_cmd.run()?,
            Command::Sync(_) => {}
        };

        Ok(())
    }
}
