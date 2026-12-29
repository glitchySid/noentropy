# How NoEntropy Works

This guide explains the internal architecture and processes behind NoEntropy's file organization.

## Overview

NoEntropy uses a multi-stage pipeline that categorizes files by extension, previews the plan, and moves files into category folders.

## User Interface Modes

NoEntropy offers two interface modes:

### TUI Mode (Default)

When you run `noentropy` without a subcommand, it launches an interactive TUI:

```
┌─────────────────────────────────────────────────────────────┐
│ NoEntropy - File Organizer                                 │
├─────────────────────────────────────────────────────────────┤
│ [Files] [Plan] [Progress]                                   │
├─────────────────────────────────────────────────────────────┤
│ Files (1/47)              │ Details                         │
│ > document.pdf            │ Name: document.pdf              │
│   image1.png              │ Size: 1.2 MB                    │
│   setup.exe               │ Extension: pdf                  │
│                           │ Path: /downloads/document.pdf   │
├─────────────────────────────────────────────────────────────┤
│ [o] Organize  [Tab] Switch view  [j/k] Navigate  [q] Quit  │
└─────────────────────────────────────────────────────────────┘
```

**TUI Workflow:**
1. **File Browser**: Browse files with keyboard navigation in Files tab
2. **Organization**: Press `o` to categorize files
3. **Plan Review**: Review proposed organization in Plan tab
4. **Confirmation**: Press `c` to confirm and execute
5. **Progress**: Monitor real-time progress in Progress tab
6. **Completion**: Press `r` to restart or `q` to quit when done

**TUI Features:**
- **Tab Navigation**: Switch between Files, Plan, and Progress tabs using `Tab`/`Shift+Tab`
- **Duplicates**: Press `d` in the Files tab to detect and delete duplicates
- **Status Display**: Shows file count and organization status
- **Interactive Controls**: Context-sensitive key bindings based on current tab and state

### CLI Mode

When you run `noentropy organize`, it uses the traditional command-line interface with step-by-step output.

## Organization Process

Both TUI and CLI modes follow the same process:

```
┌─────────────────┐
│  1. Scan Files  │ → Read all files in DOWNLOAD_FOLDER
└────────┬────────┘   (and subdirs if --recursive flag is used)
         ▼
┌──────────────────────────┐
│ 2. Categorize by Extension │ → Map each filename extension to a category
└────────┬─────────────────┘   • Unknown extensions are skipped
         ▼
┌──────────────────────┐
│  3. Preview & Confirm │ → Show organization plan
│                       │   • Ask user approval
└────────┬─────────────┘
         ▼
┌──────────────────────┐
│   4. Execute Moves    │ → Move files to organized folders
└──────────────────────┘
```

### Step 1: File Scanning

**What happens:**
- Scans the configured download folder
- Optionally scans subdirectories with `--recursive` flag
- Collects file names and paths
- Focuses on files only

**Output:** List of files ready for categorization

### Step 2: Categorize by Extension

**What happens:**
- Reads each file's extension
- Maps the extension to a category using a built-in extension table
- Returns a categorization plan for known file types
- Files with unknown extensions are skipped

**Built-in categories:**
- **Images** - jpg, jpeg, png, gif, bmp, svg, webp, ico, tiff, tif, raw, heic, heif
- **Documents** - pdf, doc, docx, txt, rtf, odt, xls, xlsx, ppt, pptx, csv, md, epub
- **Installers** - exe, msi, dmg, deb, rpm, app, appimage, pkg, snap
- **Music** - mp3, wav, flac, aac, ogg, wma, m4a, opus, aiff
- **Video** - mp4, mkv, avi, mov, wmv, flv, webm, m4v, mpeg, mpg
- **Archives** - zip, tar, gz, rar, 7z, bz2, xz, tgz, zst
- **Code** - rs, py, js, ts, java, c, cpp, h, hpp, go, rb, php, html, css, json, yaml, yml, toml, xml, sh, bash, sql

**Output:** Organization plan with category assignments

### Step 3: Preview & Confirmation

**What happens:**
- Displays complete organization plan to user
- Shows source file and destination path for each file
- Waits for user confirmation (y/n) in CLI mode
- Allows user to review before any changes are made

**User options:**
- Accept: Proceed with organization
- Decline: Cancel and exit without changes

### Step 4: Execute Moves

**What happens:**
- Creates destination directories as needed
- Moves files to their designated locations
- Records each move in the undo log
- Reports success/failure for each operation
- Displays final summary statistics

**Safety features:**
- Only moves files after user confirmation
- Tracks all operations for undo capability
- Handles errors gracefully without stopping entire process
- Creates parent directories automatically

## Undo Log System

NoEntropy tracks all file moves to enable undo functionality.

### Undo Log Design

- **Location**: `~/.config/noentropy/data/undo_log.json`
- **Format**: JSON array of move records
- **Retention**: 30 days (automatically cleaned up)
- **Status Tracking**: Completed, Undone, Failed states

### Move Record Structure

Each file move is recorded with:
- Source path (original location)
- Destination path (new location)
- Timestamp of move
- Status (completed/undone/failed)

### How Undo Works

1. **During Organization**:
   ```
   For each file moved:
   ├─ Record source path
   ├─ Record destination path
   ├─ Record timestamp
   └─ Mark as "completed"
   ```

2. **Undo Execution**:
   ```
   Load undo log
   ├─ Filter "completed" moves (not already undone)
   ├─ Show preview to user
   ├─ Request confirmation
   └─ If confirmed:
       ├─ Check destination exists
       ├─ Check source doesn't exist (avoid conflicts)
       ├─ Move file back to source
       ├─ Mark as "undone"
       └─ Clean up empty directories
   ```

3. **Conflict Handling**:
   - **Source exists**: Skip restore (prevent overwrite)
   - **Destination missing**: Skip restore (file was deleted)
   - **Permission error**: Skip restore, report error

## Duplicate Detection

NoEntropy can detect duplicate files using size pre-filtering and content hashing, then delete duplicates after confirmation. In the TUI, duplicate detection is available from the Files tab with `d`. From the CLI, use `noentropy duplicates`.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────┐
│                     NoEntropy                           │
│                  (Main Entry Point)                     │
└────────────┬──────────────────────┬────────────────────┘
             │                      │
    ┌────────▼─────────┐   ┌────────▼────────┐
    │   TUI Mode       │   │   CLI Mode      │
    │ (Interactive)    │   │ (Commands)      │
    └────────┬─────────┘   └────────┬────────┘
             │                      │
             └──────────┬───────────┘
                        │
    ┌───────────────────▼───────────────────┐
    │           Shared Components           │
    │                                       │
    │  ┌─────────────────┐  ┌─────────────┐ │
    │  │  File Scanner   │  │ Orchestrator│ │
    │  └────────┬────────┘  └─────────────┘ │
    │           │                            │
    │  ┌────────▼────────────┐               │
    │  │ Extension Categorizer│              │
    │  └────────┬────────────┘               │
    │           │                            │
    │  ┌────────▼─────────┐  ┌─────────────┐ │
    │  │   Undo Log       │  │ File Mover  │ │
    │  └──────────────────┘  └─────────────┘ │
    └────────────────────────────────────────┘
```

## TUI Architecture

The TUI is built using the `ratatui` framework and follows a modular architecture:

```
TUI Module Structure:
├── app.rs          # Application state management
├── events.rs       # Event handling and keyboard input
├── ui.rs           # UI rendering and layout
└── lib.rs          # Module exports

State Management:
├── App State         # Overall application state
├── Tab State         # Current active tab (Files/Plan/Progress)
├── File List         # Scanned files and selection
├── Organization Plan # Generated categorization plan
└── Progress          # Real-time operation progress
```

**Key TUI Components:**

1. **App State Machine**: Manages transitions between different states
   - `FileList`: Initial file browsing
   - `Fetching`: Categorizing files
   - `PlanReview`: Reviewing organization plan
   - `Moving`: Executing file moves
   - `Done`: Completion state
   - `Error`: Error handling

2. **Event Loop**: Handles keyboard input and terminal events
   - Navigation keys (j/k, ↑/↓, Tab)
   - Action keys (o, c, r, q, d)
   - Terminal resize handling

3. **UI Rendering**: Draws the interface using ratatui widgets
   - File list with details
   - Plan review table
   - Progress bar and statistics
   - Status messages

## Next Steps

- [Usage Guide](USAGE.md) - Learn how to use NoEntropy
- [Configuration Guide](CONFIGURATION.md) - Configure NoEntropy
- [Development Guide](DEVELOPMENT.md) - Contribute to NoEntropy

---

[Back to Main README](../README.md)
