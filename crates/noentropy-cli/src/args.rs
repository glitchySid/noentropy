use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Path to organize (defaults to configured download folder)
    #[arg(global = true)]
    pub path: Option<PathBuf>,

    /// Preview changes without moving files
    #[arg(long, short = 'd', global = true)]
    pub dry_run: bool,

    /// Force offline mode even if online is preferred
    #[arg(long, global = true)]
    pub offline: bool,

    /// Recursively search files in subdirectory
    #[arg(long, short = 'r', global = true)]
    pub recursive: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Organize downloads (offline-first by default)
    #[command(name = "organize")]
    Organize {
        #[arg(long, help = "Preview changes without moving files")]
        dry_run: bool,
        #[arg(long, default_value_t = 5, help = "Maximum concurrent API requests")]
        max_concurrent: usize,
        #[arg(long, help = "Use online mode (AI categorization)")]
        online: bool,
        #[arg(long, help = "Force offline mode (extension-based categorization)")]
        offline: bool,
        #[arg(long, help = "Recursively search files in subdirectory")]
        recursive: bool,
        #[arg(help = "Path to organize (defaults to configured download folder)")]
        path: Option<PathBuf>,
    },
    /// Undo the last file organization
    Undo {
        #[arg(long, help = "Preview changes without moving files")]
        dry_run: bool,
        #[arg(help = "Path to undo (defaults to configured download folder)")]
        path: Option<PathBuf>,
    },
    /// Detect and delete duplicate files
    #[command(name = "duplicates")]
    Duplicates {
        #[arg(long, help = "Recursively search files in subdirectory")]
        recursive: bool,
    },
}
