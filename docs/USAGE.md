# Usage Guide

This guide covers all the ways you can use NoEntropy to organize your files.

## Quick Start

NoEntropy offers two interface modes:

### TUI Mode (Default)
The interactive Terminal User Interface provides a visual file browser:

```bash
./noentropy
```

### CLI Mode (Commands)
Traditional command-line interface for automation and scripting:

```bash
./noentropy organize
```

Both approaches:
1. Scan your configured downloads folder
2. Categorize files by extension
3. Show you a preview of the organization plan
4. Ask for confirmation before moving files
5. Execute the organization if you approve

## Commands

| Command | Description |
|---------|-------------|
| (default) | Launch interactive TUI |
| `organize` | Organize files by extension (CLI mode) |
| `undo` | Undo the last file organization |
| `duplicates` | Detect and delete duplicate files |

## TUI Mode (Default)

Running `noentropy` without a subcommand launches the interactive TUI:

```bash
# Launch TUI
./noentropy

# TUI with dry-run mode (preview only)
./noentropy --dry-run

# TUI for specific folder
./noentropy /path/to/folder

# TUI with recursive mode
./noentropy --recursive
```

### TUI Features

**File Browser Tab**
- Scrollable list of files in the target directory
- File details panel showing name, size, extension, and path
- Keyboard navigation with `j/k` or `↑/↓` arrows
- Press `o` to start organization
- Press `d` to detect and delete duplicates

**Plan Review Tab**
- View the generated organization plan
- See where each file will be moved
- Navigate with `j/k` or `↑/↓` arrows
- Press `c` to confirm and execute the plan

**Progress Tab**
- Real-time progress bar during file moves
- Statistics showing moved files, errors, and remaining files
- Status updates throughout the process
- Press `r` to restart when complete or `q` to quit

**Keyboard Shortcuts**
- `j` or `↓`: Move selection down
- `k` or `↑`: Move selection up
- `Tab`: Switch to next tab
- `Shift+Tab`: Switch to previous tab
- `o`: Start organization (Files tab)
- `c`: Confirm plan (Plan tab)
- `d`: Detect and delete duplicates (Files tab)
- `r`: Restart after completion/error
- `q`: Quit
- `Esc`: Return to files from duplicate results

## Organize Command (CLI Mode)

The `organize` command provides the traditional command-line interface for file organization.

### Basic Usage

```bash
# Organize downloads folder (CLI mode)
./noentropy organize
```

### Path Specification

Organize any directory instead of the configured download folder:

```bash
./noentropy organize /path/to/folder
./noentropy organize .
./noentropy organize ./subfolder
```

**Features:**
- Path validation ensures the directory exists and is accessible
- Path normalization resolves `.`, `..`, and symlinks for consistency
- Works with all other options (`--dry-run`, `--recursive`, etc.)

### Dry-Run Mode

Preview what NoEntropy would do without actually moving any files:

```bash
./noentropy organize --dry-run
```

**Example output:**
```
Categorized files:
  Images: 1 file(s)
  Documents: 2 file(s)
  Installers: 1 file(s)

INFO: Dry run mode - skipping file moves.
Done!
```

### Recursive Mode

Organize files in subdirectories recursively:

```bash
./noentropy organize --recursive
```

**What it does:**
- Scans all subdirectories within your download folder
- Organizes files from the entire directory tree
- Maintains relative folder structure when creating categories

### Combined Options

```bash
./noentropy organize --dry-run --recursive
./noentropy organize . --dry-run
./noentropy organize /path/to/folder --recursive
```

## Undo Command

NoEntropy tracks all file moves and allows you to undo them.

### Basic Undo

Revert the last file organization:

```bash
./noentropy undo
```

**Example output:**
```
--- UNDO PREVIEW ---
INFO: will restore 5 files:
  Documents/report.pdf -> Downloads/
  Documents/Notes/notes.txt -> Downloads/
  Code/Config/config.yaml -> Downloads/
  Code/Scripts/script.py -> Downloads/
  Images/photo.png -> Downloads/

Do you want to undo these changes? [y/N]: y

--- UNDOING MOVES ---
Restored: Documents/report.pdf -> Downloads/
...

UNDO COMPLETE!
Files restored: 5, Skipped: 0, Failed: 0
```

### Undo with Custom Path

Undo organization in a specific directory:

```bash
./noentropy undo /path/to/folder
```

### Undo Dry-Run

Preview what would be undone without actually reversing changes:

```bash
./noentropy undo --dry-run
```

### Undo Features

- **Preview Before Action**: Always shows what will be undone before executing
- **Conflict Detection**: Checks if source path already exists before restoring
- **Missing File Handling**: Gracefully handles files that were deleted after move
- **Partial Undo Support**: Continues even if some operations fail
- **Empty Directory Cleanup**: Automatically removes empty directories after undo
- **History Retention**: Keeps undo history for 30 days with auto-cleanup

## Duplicates Command

### Detect Duplicate Files

Find duplicate files in your downloads folder:

```bash
./noentropy duplicates
```

### Recursive Duplicate Search

Search for duplicates in subdirectories as well:

```bash
./noentropy duplicates --recursive
```

## Interactive Confirmation

Before moving files, NoEntropy shows you the organization plan:

```
--- EXECUTION PLAN ---
Plan: image1.png -> Images/
Plan: document.pdf -> Documents/
Plan: setup.exe -> Installers/
...

Do you want to apply these changes? [y/N]:
```

**Options:**
- Type `y` or `yes` to proceed with organization
- Type `n`, `no`, or press Enter to cancel

## Changing Configuration

Edit your config file manually:

```bash
nano ~/.config/noentropy/config.toml
```

Update the `download_folder` value and save. See the [Configuration Guide](CONFIGURATION.md) for details.

## Typical Workflows

### First-Time User Workflow

1. Install NoEntropy
2. Test with dry-run:
   ```bash
   ./noentropy organize --dry-run
   ```
3. Review the organization plan
4. If satisfied, run without dry-run:
   ```bash
   ./noentropy organize
   ```

### Recovery Workflow

If organization didn't work as expected:

1. Undo the changes:
   ```bash
   ./noentropy undo
   ```
2. Test with dry-run again
3. Re-run organization

## Tips and Best Practices

1. **Start with dry-run**: Always test first
2. **Review the plan**: Don't blindly accept the organization plan
3. **Use undo when needed**: Don't hesitate to undo and reorganize
4. **Regular organization**: Run NoEntropy regularly to keep folders tidy
5. **Backup important files**: Always maintain backups of critical files

## Command Reference

### Global Options

```
Usage: noentropy [OPTIONS] [PATH] [COMMAND]

Arguments:
  [PATH]  Path to organize (defaults to configured download folder)

Options:
  -d, --dry-run    Preview changes without moving files
  -r, --recursive  Recursively search files in subdirectory
  -h, --help       Print help
  -V, --version    Print version

Commands:
  organize    Organize downloads
  undo        Undo the last file organization
  duplicates  Detect and delete duplicate files
  help        Print this message or the help of the given subcommand(s)
```

### Organize Options

```
Usage: noentropy organize [OPTIONS] [PATH]

Arguments:
  [PATH]  Path to organize (defaults to configured download folder)

Options:
  -d, --dry-run    Preview changes without moving files
  -r, --recursive  Recursively search files in subdirectory
  -h, --help       Print help
```

### Undo Options

```
Usage: noentropy undo [OPTIONS] [PATH]

Arguments:
  [PATH]  Path to undo (defaults to configured download folder)

Options:
  -d, --dry-run    Preview changes without moving files
  -h, --help       Print help
```

### Duplicates Options

```
Usage: noentropy duplicates [OPTIONS]

Options:
  -r, --recursive    Recursively search files in subdirectory
  -h, --help         Print help
```

## Next Steps

- [How It Works](HOW_IT_WORKS.md) - Understand the organization process
- [Configuration Guide](CONFIGURATION.md) - Learn about configuration options
- [Troubleshooting](TROUBLESHOOTING.md) - Solve common issues

---

[Back to Main README](../README.md)
