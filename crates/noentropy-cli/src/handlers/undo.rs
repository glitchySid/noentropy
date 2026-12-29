use crate::Command;
use noentropy_core::path_utils::validate_and_normalize_path;
use noentropy_core::error::Result;
use noentropy_settings::config::Config;
use noentropy_storage::undo_log::UndoLog;
use colored::*;
use std::path::PathBuf;

pub async fn handle_undo(command: &Command, download_path: PathBuf) -> Result<()> {
    let undo_log_path = Config::get_undo_log_path()?;
    handle_undo_with_log_path(command, download_path, undo_log_path).await
}

pub async fn handle_undo_with_log_path(
    command: &Command,
    download_path: PathBuf,
    undo_log_path: PathBuf,
) -> Result<()> {
    if !undo_log_path.exists() {
        println!("{}", "No undo log found. Nothing to undo.".yellow());
        return Ok(());
    }

    let mut undo_log = UndoLog::load_or_create(&undo_log_path, false);

    if !undo_log.has_completed_moves() {
        println!("{}", "No completed moves to undo.".yellow());
        return Ok(());
    }

    let (dry_run, path) = match command {
        Command::Undo { dry_run, path } => (*dry_run, path),
        _ => unreachable!(),
    };

    let target_path = path.as_ref().cloned().unwrap_or(download_path);

    let target_path = match validate_and_normalize_path(&target_path).await {
        Ok(normalized) => normalized,
        Err(e) => {
            println!("{}", format!("ERROR: {}", e).red());
            return Ok(());
        }
    };

    noentropy_files::undo_moves(&target_path, &mut undo_log, dry_run)?;

    if let Err(e) = undo_log.save(&undo_log_path) {
        eprintln!(
            "{}",
            format!(
                "WARNING: Failed to save undo log to '{}': {}. Your undo history may be incomplete.",
                undo_log_path.display(),
                e
            )
            .yellow()
        );
    }

    Ok(())
}
