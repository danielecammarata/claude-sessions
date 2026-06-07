use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cs", about = "Manage Claude Code sessions", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// List all sessions (default when no subcommand given)
    List,
    /// Show the conversation of a session
    Show {
        /// Session ID or prefix
        id: String,
    },
    /// Rename a session
    Rename {
        /// Session ID or prefix
        id: String,
        /// New name
        name: String,
    },
    /// Delete a session
    Delete {
        /// Session ID or prefix
        id: String,
        /// Skip confirmation prompt
        #[arg(short, long)]
        yes: bool,
    },
    /// Show usage statistics
    Stats,
}
