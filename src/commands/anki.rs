use crate::anki::backup_database;
use anyhow::Result;
use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct AnkiCommand {
    #[clap(subcommand)]
    pub anki_subcommands: AnkiSubcommands,
}

#[derive(Debug, Subcommand)]
pub enum AnkiSubcommands {
    BackupDB,
}

impl AnkiCommand {
    pub fn run(&self) -> Result<()> {
        match &self.anki_subcommands {
            AnkiSubcommands::BackupDB => backup_database()?,
        };
        Ok(())
    }
}
