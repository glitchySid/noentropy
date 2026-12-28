use noentropy_cli::path_utils::validate_and_normalize_path;
use noentropy_core::error::Result;
use noentropy_files::duplicate::execute_delete_silent;
use noentropy_files::execute_move_silent;
use noentropy_core::models::OrganizationPlan;
use noentropy_settings::config::Config;
use noentropy_storage::UndoLog;
use super::app::{App, AppState, Tab};
use super::ui::draw;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::path::PathBuf;
use std::time::Duration;

const UNDO_LOG_RETENTION_SECONDS: u64 = 30 * 24 * 60 * 60;

pub async fn run_app(
    config: Config,
    target_path: Option<PathBuf>,
    recursive: bool,
    dry_run: bool,
) -> Result<()> {
    // Validate and normalize the target path
    let target_path = match target_path {
        Some(p) => validate_and_normalize_path(&p).await?,
        None => validate_and_normalize_path(&config.download_folder).await?,
    };

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let mut app = App::new(config.clone(), target_path.clone(), recursive, dry_run);

    // Scan files initially
    app.scan_files();

    // Initialize cache and undo log
    let undo_log_path = Config::get_undo_log_path()?;
    let mut undo_log = UndoLog::load_or_create(&undo_log_path, true);
    undo_log.cleanup_old_entries(UNDO_LOG_RETENTION_SECONDS);

    // Main event loop
    let result = run_event_loop(&mut terminal, &mut app, &config, &mut undo_log).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = undo_log.save(&undo_log_path) {
        eprintln!("Warning: Failed to save undo log: {}", e);
    }

    result
}

async fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    config: &Config,
    undo_log: &mut UndoLog,
) -> Result<()> {
    let mut online_check: Option<tokio::task::JoinHandle<std::result::Result<(), String>>> = None;

    loop {
        terminal.draw(|frame| draw(frame, app))?;

        // Non-blocking event poll with timeout
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Char('q') => {
                    app.should_quit = true;
                }
                KeyCode::Tab => {
                    app.next_tab();
                }
                KeyCode::BackTab => {
                    app.previous_tab();
                }
                KeyCode::Down | KeyCode::Char('j') => match app.tab {
                    Tab::Files => app.next_file(),
                    Tab::Plan => app.next_plan_item(),
                    Tab::Progress => {}
                },
                KeyCode::Up | KeyCode::Char('k') => match app.tab {
                    Tab::Files => app.previous_file(),
                    Tab::Plan => app.previous_plan_item(),
                    Tab::Progress => {}
                },
                KeyCode::Char('o') => {
                    if matches!(app.state, AppState::FileList) {
                        // Start organization
                        app.start_fetching();
                        terminal.draw(|frame| draw(frame, app))?;

                        match fetch_organization_plan(app).await {
                            Ok(plan) => {
                                app.set_plan(plan);
                            }
                            Err(e) => {
                                app.set_error(e.to_string());
                            }
                        }
                    }
                }
                KeyCode::Char('c') => {
                    if matches!(app.state, AppState::PlanReview) {
                        // Confirm and execute
                        app.start_moving();
                        terminal.draw(|frame| draw(frame, app))?;

                        execute_organization(app, undo_log);
                        app.finish();
                    }
                }
                KeyCode::Char('r') => {
                    if matches!(app.state, AppState::Done | AppState::Error(_)) {
                        // Restart
                        *app = App::new(
                            config.clone(),
                            app.target_path.clone(),
                            app.recursive,
                            app.dry_run,
                        );
                        app.scan_files();
                    }
                }
                KeyCode::Char('d') => {
                    if matches!(app.state, AppState::FileList) {
                        app.start_duplicate_scan();
                        terminal.draw(|frame| draw(frame, app))?;

                        match execute_delete_silent() {
                            Ok(summary) => app.set_duplicate_result(summary),
                            Err(e) => app.set_error(e.to_string()),
                        }
                    }
                }
                KeyCode::Esc => {
                    if matches!(app.state, AppState::DuplicateResult(_)) {
                        app.state = AppState::FileList;
                        app.status_message = format!("Found {} files", app.total_files);
                    }
                }
                _ => {}
            }
        }

        // Poll the background online-connectivity probe (non-blocking)
        if let Some(handle) = online_check.take() {
            if handle.is_finished() {
                match handle.await {
                    Ok(Ok(())) => {
                        app.online_requested = true;
                        app.online_available = true;
                        app.offline = false;
                        app.status_message = "Online mode enabled ✓".to_string();
                        if let Err(e) = app.config.clone().set_prefer_online_silent(true) {
                            app.status_message =
                                format!("Online mode ✓ (failed to save pref: {})", e);
                        }
                    }
                    Ok(Err(e)) => {
                        app.status_message = format!("Online unavailable: {}", e);
                    }
                    Err(_) => {
                        app.status_message = "Online check failed".to_string();
                    }
                }
            } else {
                online_check = Some(handle);
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

async fn fetch_organization_plan(app: &App) -> Result<OrganizationPlan> {
    let batch = app.batch.as_ref().ok_or("No files to organize")?;

    // Use offline categorization
    use noentropy_files::categorize_files_offline;
    let result = categorize_files_offline(batch.filenames.clone());
    Ok(result.plan)
}

fn execute_organization(app: &mut App, undo_log: &mut UndoLog) {
    let Some(plan) = app.plan.take() else {
        app.set_error("No plan to execute".to_string());
        return;
    };

    if app.dry_run {
        // Dry run - just simulate
        app.moved_count = plan.files.len();
        app.progress = plan.files.len();
        app.plan = Some(plan);
        return;
    }

    // Execute the move using silent version (no console output)
    match execute_move_silent(&app.target_path, plan.clone(), Some(undo_log)) {
        Ok(summary) => {
            app.moved_count = summary.moved_count();
            app.error_count = summary.error_count();
            app.progress = app.moved_count + app.error_count;
        }
        Err(e) => {
            app.set_error(format!("Move failed: {}", e));
        }
    }
    app.plan = Some(plan);
}
