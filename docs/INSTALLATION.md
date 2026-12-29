# Installation Guide

This guide covers different ways to install and set up NoEntropy on your system.

## Option 1: Download Pre-built Binary

The easiest way to get started is to download a pre-built binary for your operating system.

### Step 1: Download the Binary

Visit the [releases page](https://github.com/glitchySid/noentropy/releases) and download the appropriate archive for your system:

| Operating System | Architecture | File to Download |
|------------------|--------------|------------------|
| Linux | x86_64 | `noentropy-x86_64-unknown-linux-gnu.tar.gz` |
| macOS | x86_64 (Intel) | `noentropy-x86_64-apple-darwin.tar.gz` |
| macOS | arm64 (Apple Silicon) | `noentropy-aarch64-apple-darwin.tar.gz` |
| Windows | x86_64 | `noentropy-x86_64-pc-windows-msvc.zip` |

Or download directly from the command line:

**Linux:**
```bash
curl -LO https://github.com/glitchySid/noentropy/releases/latest/download/noentropy-x86_64-unknown-linux-gnu.tar.gz
```

**macOS (Intel):**
```bash
curl -LO https://github.com/glitchySid/noentropy/releases/latest/download/noentropy-x86_64-apple-darwin.tar.gz
```

**macOS (Apple Silicon):**
```bash
curl -LO https://github.com/glitchySid/noentropy/releases/latest/download/noentropy-aarch64-apple-darwin.tar.gz
```

**Windows (PowerShell):**
```powershell
Invoke-WebRequest -Uri "https://github.com/glitchySid/noentropy/releases/latest/download/noentropy-x86_64-pc-windows-msvc.zip" -OutFile "noentropy.zip"
```

### Step 2: Extract the Archive

**Linux/macOS:**
```bash
tar -xzf noentropy-x86_64-unknown-linux-gnu.tar.gz
```

**Windows:**
Right-click the downloaded zip file and select "Extract All..." or use PowerShell:
```powershell
Expand-Archive -Path "noentropy.zip" -DestinationPath "noentropy"
```

### Step 3: Add to PATH

You need to add the folder containing `noentropy` to your system's PATH so you can run it from anywhere.

#### Linux/macOS

**Option A: User-level (recommended, no sudo required)**

```bash
mkdir -p ~/.local/bin
mv noentropy ~/.local/bin/
export PATH="$HOME/.local/bin:$PATH"
noentropy --help
```

To make this permanent, add this line to your shell configuration file:

**For bash (`~/.bashrc` or `~/.bash_profile`):**
```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

**For zsh (`~/.zshrc`):**
```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

**Option B: System-wide (requires sudo)**

```bash
sudo mv noentropy /usr/local/bin/
noentropy --help
```

#### Windows

**Option A: Automatic Installation (Recommended)**

```powershell
Invoke-WebRequest -Uri "https://github.com/glitchySid/noentropy/releases/latest/download/install.ps1" -OutFile "install.ps1"
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser -Force
.\install.ps1
```

Installer options:

```powershell
# Install specific version
.\install.ps1 -Version "1.0.4"

# Install to custom path
.\install.ps1 -InstallPath "C:\NoEntropy"

# Force overwrite existing installation
.\install.ps1 -Force
```

**Option B: Manual Installation**

1. **Download the Windows binary** from [releases](https://github.com/glitchySid/noentropy/releases)
2. **Extract the archive** to get `noentropy.exe`
3. **Choose installation location:**

   **User-level (recommended):**
   ```powershell
   New-Item -ItemType Directory -Force -Path "$env:USERPROFILE\AppData\Local\NoEntropy"
   Move-Item -Path ".\noentropy.exe" -Destination "$env:USERPROFILE\AppData\Local\NoEntropy\"
   $path = [Environment]::GetEnvironmentVariable("PATH", "User")
   $newPath = "$path;$env:USERPROFILE\AppData\Local\NoEntropy"
   [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
   ```

   **System-wide (requires Administrator):**
   ```powershell
   Move-Item -Path ".\noentropy.exe" -Destination "C:\Program Files\NoEntropy\noentropy.exe"
   $path = [Environment]::GetEnvironmentVariable("PATH", "Machine")
   $newPath = "$path;C:\Program Files\NoEntropy"
   [Environment]::SetEnvironmentVariable("PATH", $newPath, "Machine")
   ```

4. **Restart your terminal** for PATH changes to take effect
5. **Verify installation:** `noentropy --help`

### Step 4: Verify Installation

```bash
noentropy --help
```

You should see the help message with available options.

---

## Option 2: Build from Source

If you prefer to build from source or want the latest development version:

### Prerequisites

- **Rust 2024 Edition** or later - Install from [rustup.rs](https://rustup.rs/)
- **Git** - For cloning the repository

### Step 1: Clone the Repository

```bash
git clone https://github.com/glitchySid/noentropy.git
cd noentropy
```

### Step 2: Build the Application

```bash
cargo build --release
```

The binary will be located at `target/release/noentropy`.

### Step 3: Install Globally (Optional)

**Linux/macOS:**
```bash
mkdir -p ~/.local/bin
cp target/release/noentropy ~/.local/bin/
noentropy --help
```

**Windows:**
```powershell
New-Item -ItemType Directory -Force -Path "$env:USERPROFILE\AppData\Local\NoEntropy"
Copy-Item -Path ".\target\release\noentropy.exe" -Destination "$env:USERPROFILE\AppData\Local\NoEntropy\"
```

---

## First-Run Setup

On first run, NoEntropy will guide you through an interactive setup process if configuration is missing:

- **Missing download folder?** → You'll be prompted to specify it (with default suggestion)

Configuration is automatically saved to:

| OS | Path |
|----|------|
| Linux/macOS | `~/.config/noentropy/config.toml` |
| Windows | `%APPDATA%\NoEntropy\config.toml` |

### Manual Configuration

Alternatively, you can manually create the configuration file:

**Linux/macOS:**
```bash
mkdir -p ~/.config/noentropy
cp config.example.toml ~/.config/noentropy/config.toml
nano ~/.config/noentropy/config.toml
```

**Windows:**
```powershell
New-Item -ItemType Directory -Force -Path "$env:APPDATA\NoEntropy"
Copy-Item -Path ".\config.example.toml" -Destination "$env:APPDATA\NoEntropy\config.toml"
notepad "$env:APPDATA\NoEntropy\config.toml"
```

See the [Configuration Guide](CONFIGURATION.md) for detailed configuration options.

---

## Verification

To verify your installation works correctly:

```bash
noentropy --help
```

If you see the help output, installation was successful!

To test file organization:

```bash
noentropy --dry-run
```

You should see NoEntropy scan your folder and display an organization plan without moving any files.

---

## Next Steps

- [Configure NoEntropy](CONFIGURATION.md) - Learn about configuration options
- [Usage Guide](USAGE.md) - Learn how to use NoEntropy effectively
- [How It Works](HOW_IT_WORKS.md) - Understand the organization process

---

## Troubleshooting

If you encounter issues during installation, check the [Troubleshooting Guide](TROUBLESHOOTING.md).

Common installation issues:

- **"noentropy: command not found"**: The folder is not in your PATH. Restart your terminal or run `source ~/.bashrc` (or `source ~/.zshrc`).
- **Permission denied (Linux/macOS)**: Make sure the binary has execute permissions: `chmod +x noentropy`
- **Windows PATH not updating**: Restart your terminal or computer after adding to PATH.
- **Rust not installed**: Install Rust from [rustup.rs](https://rustup.rs/)
- **Build errors**: Ensure you have the latest Rust toolchain: `rustup update`

---

[Back to Main README](../README.md)
