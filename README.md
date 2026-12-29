# NoEntropy 🗂️

> File organizer that sorts your messy Downloads folder by file extension

![Rust](https://img.shields.io/badge/rust-2024-orange)
![License](https://img.shields.io/badge/license-MIT-blue)
![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey)

## About

NoEntropy is a command-line tool that organizes your Downloads folder automatically. It categorizes files by extension into folders such as Images, Documents, Installers, Music, Video, Archives, and Code. Files with unknown extensions are skipped.

## Features

- **Extension-Based Categorization** - Sorts files into built-in category folders
- **Dry-Run Mode** - Preview changes without moving any files
- **Recursive Mode** - Organize files in subdirectories
- **Custom Paths** - Organize any directory, not just Downloads
- **Undo Support** - Revert file organization changes
- **Duplicate Detection** - Find and delete duplicate files
- **Interactive TUI** - Browse files, review the plan, and move files visually
- **Keyboard Navigation** - Efficient terminal workflow

## Quick Start

### Download Pre-built Binary

Download the latest release for your operating system from [releases](https://github.com/glitchySid/noentropy/releases):

| OS | Download |
|----|----------|
| Linux x86_64 | `noentropy-x86_64-unknown-linux-gnu.tar.gz` |
| macOS x86_64 | `noentropy-x86_64-apple-darwin.tar.gz` |
| macOS arm64 | `noentropy-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `noentropy-x86_64-pc-windows-msvc.zip` |

**Linux/macOS:**
```bash
curl -LO https://github.com/glitchySid/noentropy/releases/latest/download/noentropy-x86_64-unknown-linux-gnu.tar.gz
tar -xzf noentropy-x86_64-unknown-linux-gnu.tar.gz

mkdir -p ~/.local/bin
mv noentropy ~/.local/bin/
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc  # or ~/.zshrc
source ~/.bashrc

noentropy --help
```

**Windows:**
```powershell
Invoke-WebRequest -Uri "https://github.com/glitchySid/noentropy/releases/latest/download/noentropy-x86_64-pc-windows-msvc.zip" -OutFile "noentropy.zip"
Expand-Archive -Path "noentropy.zip" -DestinationPath "noentropy"
```

See the [Installation Guide](docs/INSTALLATION.md) for detailed instructions.

### Build from Source

```bash
git clone https://github.com/glitchySid/noentropy.git
cd noentropy
cargo build --release
./target/release/noentropy
```

### First Run

On first run, NoEntropy asks for the folder you want to organize and saves it to `~/.config/noentropy/config.toml`.

### Basic Usage

```bash
# Launch interactive TUI (default mode)
./noentropy

# Organize your downloads folder (CLI mode)
./noentropy organize

# Organize a specific directory
./noentropy organize /path/to/folder

# Preview changes without moving files
./noentropy organize --dry-run

# Organize current directory with preview
./noentropy organize . --dry-run

# Use TUI with dry-run mode
./noentropy --dry-run

# Use TUI for specific folder
./noentropy /path/to/folder

# Use TUI with recursive mode
./noentropy --recursive

# Undo the last organization
./noentropy undo

# Find and delete duplicate files
./noentropy duplicates --recursive
```

## Documentation

Comprehensive documentation is available in the `docs/` directory:

- **[Installation Guide](docs/INSTALLATION.md)** - Detailed installation instructions and setup
- **[Configuration Guide](docs/CONFIGURATION.md)** - Configure folders and configuration options
- **[Usage Guide](docs/USAGE.md)** - Command-line options and usage examples
- **[How It Works](docs/HOW_IT_WORKS.md)** - Architecture and internal processes
- **[Troubleshooting](docs/TROUBLESHOOTING.md)** - Common issues and solutions
- **[Development Guide](docs/DEVELOPMENT.md)** - Project structure and development setup
- **[Contributing Guide](docs/CONTRIBUTING.md)** - How to contribute to NoEntropy

## Example Output

### TUI Mode

```
+---------------------------------------------------+
| NoEntropy - File Organizer                        |
+---------------------------------------------------+
| [Files] [Plan] [Progress]                         |
+---------------------------------------------------+
| Files (1/47)            | Details                 |
| > document.pdf          | Name: document.pdf      |
|   image1.png            | Size: 1.2 MB            |
|   setup.exe             | Extension: pdf          |
+---------------------------------------------------+
| [o] Organize  [Tab] Switch view  [j/k] Navigate   |
+---------------------------------------------------+
```

### CLI Mode

```bash
$ ./noentropy organize

Found 47 files to organize.
Categorizing files by extension...

Categorized files:
  Documents: 12 file(s)
  Images: 15 file(s)
  Installers: 3 file(s)

--- EXECUTION PLAN ---
Plan: image1.png -> Images/
Plan: document.pdf -> Documents/
Plan: setup.exe -> Installers/
...

Do you want to apply these changes? [y/N]: y

--- MOVING FILES ---
Moved: image1.png -> Images/
Moved: document.pdf -> Documents/
Moved: setup.exe -> Installers/
...

Organization Complete!
Files moved: 47, Errors: 0
Done!
```

## Commands

NoEntropy offers two interface modes:

### TUI Mode (Default)
Running `noentropy` without a subcommand launches the interactive Terminal User Interface:

```bash
# Launch TUI
./noentropy

# TUI with options
./noentropy --dry-run --recursive
./noentropy /path/to/folder
```

### CLI Mode (Commands)
Use subcommands for traditional command-line interface:

| Command | Description |
|---------|-------------|
| `noentropy organize` | Organize files by extension |
| `noentropy undo` | Undo the last file organization |
| `noentropy duplicates` | Detect and delete duplicate files |

### TUI Features

- **File Browser**: Scrollable list of files with details (name, size, extension, path)
- **Organization Plan**: Preview categorization before confirming
- **Progress Tracking**: Real-time progress bar and statistics
- **Keyboard Navigation**:
  - `j/k` or `↑/↓`: Navigate file list
  - `Tab`/`Shift+Tab`: Switch between Files/Plan/Progress tabs
  - `o`: Start organization (from Files tab)
  - `c`: Confirm and execute plan (from Plan tab)
  - `d`: Detect and delete duplicates (from Files tab)
  - `r`: Restart after completion/error
  - `q`: Quit

### Organize Command (CLI Mode)

Organize files in your downloads folder or any custom directory:

```bash
# Organize downloads folder
noentropy organize

# Organize specific directory
noentropy organize /path/to/folder

# Organize current directory
noentropy organize .

# Preview without making changes
noentropy organize --dry-run

# Recursively scan subdirectories
noentropy organize --recursive

# Combine options
noentropy organize /path/to/folder --dry-run --recursive
```

### Undo Command

Revert the last file organization:

```bash
# Undo last organization in downloads folder
noentropy undo

# Preview undo without making changes
noentropy undo --dry-run

# Undo in specific directory
noentropy undo /path/to/folder
```

### Duplicates Command

Find and delete duplicate files:

```bash
# Find duplicates in downloads folder
noentropy duplicates

# Recursively search subdirectories
noentropy duplicates --recursive
```

## Custom Path Support

NoEntropy supports organizing any directory, not just your configured Downloads folder:

```bash
# Organize current directory
noentropy organize .

# Organize specific folder
noentropy organize /path/to/folder

# Organize project folder recursively
noentropy organize ./my-project --recursive

# Preview organization of current directory
noentropy organize . --dry-run
```

Features:

- **Path Validation**: Ensures the directory exists and is accessible
- **Path Normalization**: Resolves `.`, `..`, and symlinks for consistency
- **Full Compatibility**: Works with all options (`--dry-run`, `--recursive`, etc.)
- **Security**: Prevents path traversal attacks and invalid paths

## Key Features Explained

### Categories

NoEntropy categorizes files by extension into these built-in groups:

- **Images** - jpg, jpeg, png, gif, bmp, svg, webp, ico, tiff, raw, heic, heif
- **Documents** - pdf, doc, docx, txt, rtf, odt, xls, xlsx, ppt, pptx, csv, md, epub
- **Installers** - exe, msi, dmg, deb, rpm, app, appimage, pkg, snap
- **Music** - mp3, wav, flac, aac, ogg, wma, m4a, opus, aiff
- **Video** - mp4, mkv, avi, mov, wmv, flv, webm, m4v, mpeg, mpg
- **Archives** - zip, tar, gz, rar, 7z, bz2, xz, tgz, zst
- **Code** - rs, py, js, ts, java, c, cpp, h, hpp, go, rb, php, html, css, json, yaml, yml, toml, xml, sh, bash, sql

Files with unknown extensions are skipped.

### Undo Functionality

Made a mistake? Easily undo the last organization:

```bash
noentropy undo
```

All file moves are tracked for 30 days with conflict detection and safety features.

## Requirements

- **Rust 2024 Edition** or later (if building from source)

## Command-Line Reference

### Global Usage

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

### Organize Command Options

```
Usage: noentropy organize [OPTIONS] [PATH]

Arguments:
  [PATH]  Path to organize (defaults to configured download folder)

Options:
  -d, --dry-run    Preview changes without moving files
  -r, --recursive  Recursively search files in subdirectory
  -h, --help       Print help
```

### Undo Command Options

```
Usage: noentropy undo [OPTIONS] [PATH]

Arguments:
  [PATH]  Path to undo (defaults to configured download folder)

Options:
  -d, --dry-run    Preview changes without moving files
  -h, --help       Print help
```

### Duplicates Command Options

```
Usage: noentropy duplicates [OPTIONS]

Options:
  -r, --recursive    Recursively search files in subdirectory
  -h, --help         Print help
```

See the [Usage Guide](docs/USAGE.md) for detailed examples and workflows.

## Project Structure

```
noentropy/
├── crates/
│   ├── noentropy-cli/       # Command-line interface
│   ├── noentropy-core/      # Core models and path utilities
│   ├── noentropy-files/     # File detection, categorization, moving, undo, duplicates
│   ├── noentropy-settings/  # Configuration management
│   ├── noentropy-storage/   # Cache and undo log
│   └── noentropy-tui/       # Terminal User Interface
├── docs/                    # Documentation
├── src/                     # Application entry point
├── Cargo.toml
└── README.md
```

See the [Development Guide](docs/DEVELOPMENT.md) for detailed architecture information.

## Contributing

Contributions are welcome! Please see our [Contributing Guide](docs/CONTRIBUTING.md) for:

- How to report bugs
- How to suggest features
- Development setup
- Code standards
- Pull request process

## Future Enhancements

- [x] Recursive Mode
- [x] Undo Functionality
- [ ] GUI Version
- [ ] Watch Mode

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- Inspired by the endless struggle to keep Downloads folders organized

## Support

- Check the [Troubleshooting Guide](docs/TROUBLESHOOTING.md) for common issues
- Browse [GitHub Issues](https://github.com/glitchySid/noentropy/issues) for known problems
- Create a new issue for bugs or feature requests
- Star this repository if you find it useful!

---
