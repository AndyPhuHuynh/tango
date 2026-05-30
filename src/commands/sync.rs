use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct SyncCommand {
    #[clap(subcommand)]
    pub sync_subcommands: SyncSubcommands,
}

#[derive(Debug, Subcommand)]
pub enum SyncSubcommands {
    AnkiToObsidian,
    ObsidianToAnki,
}
