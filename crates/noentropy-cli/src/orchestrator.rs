use crate::Args;
use crate::Command;
use crate::handlers::handle_offline_organization;
use colored::*;
use noentropy_core::error::Result;
use noentropy_core::path_utils::validate_and_normalize_path;
use noentropy_files::FileBatch;
use noentropy_settings::config::Config;
use noentropy_storage::undo_log::UndoLog;

fn initialize_undo_log() -> Result<(UndoLog, std::path::PathBuf)> {
    const UNDO_LOG_RETENTION_SECONDS: u64 = 30 * 24 * 60 * 60;
    let undo_log_path = Config::get_undo_log_path()?;
    let mut undo_log = UndoLog::load_or_create(&undo_log_path, false);
    undo_log.cleanup_old_entries(UNDO_LOG_RETENTION_SECONDS);
    Ok((undo_log, undo_log_path))
}

async fn resolve_target_path(args: &Args, config: &Config) -> Option<std::path::PathBuf> {
    let target_path = match &args.command {
        Some(Command::Organize { path, .. }) => path
            .as_ref()
            .cloned()
            .unwrap_or_else(|| config.download_folder.clone()),
        Some(Command::Undo { path, .. }) => path
            .as_ref()
            .cloned()
            .unwrap_or_else(|| config.download_folder.clone()),
        _ => config.download_folder.clone(),
    };

    match validate_and_normalize_path(&target_path).await {
        Ok(normalized) => Some(normalized),
        Err(e) => {
            println!("{}", format!("ERROR: {}", e).red());
            None
        }
    }
}

pub async fn handle_organization(args: Args, config: Config) -> Result<()> {
    let (mut undo_log, undo_log_path) = initialize_undo_log()?;

    let Some(target_path) = resolve_target_path(&args, &config).await else {
        return Ok(());
    };

    let (batch, dry_run) = match &args.command {
        Some(Command::Organize {
            recursive, dry_run, ..
        }) => (FileBatch::from_path(&target_path, *recursive), *dry_run),
        _ => unreachable!(),
    };

    if batch.filenames.is_empty() {
        println!("{}", "No files found to organize!".yellow());
        return Ok(());
    }

    println!("Found {} files to organize.", batch.count());

    handle_offline_organization(batch, &target_path, dry_run, &mut undo_log)?;

    if let Err(e) = undo_log.save(&undo_log_path) {
        eprintln!("Warning: Failed to save undo log: {}", e);
    }

    Ok(())
}
