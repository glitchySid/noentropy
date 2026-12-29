# Configuration Guide

NoEntropy uses a simple TOML configuration file to store your download folder path and available categories.

## Configuration File Location

NoEntropy stores configuration in `~/.config/noentropy/config.toml` following XDG Base Directory specifications.

**Platform-specific paths:**
- **Linux/macOS**: `~/.config/noentropy/config.toml`
- **Windows**: `C:\Users\<username>\AppData\Roaming\noentropy\config.toml`

## Basic Configuration

```toml
download_folder = "/home/user/Downloads"
categories = ["Images", "Documents", "Installers", "Music", "Video", "Archives", "Code", "Misc"]
```

## Configuration Options

| Setting | Description | Example | Required |
|---------|-------------|---------|----------|
| `download_folder` | Path to folder to organize | `/home/user/Downloads` | Yes |
| `categories` | Categories stored in configuration | `["Images", "Documents", "Misc"]` | No |

## Categories

NoEntropy categorizes files by extension into these built-in groups. Files with unknown extensions are skipped.

- **Images** - PNG, JPG, GIF, SVG, etc.
- **Documents** - PDF, DOC, DOCX, TXT, MD, etc.
- **Installers** - EXE, DMG, APP, PKG, etc.
- **Music** - MP3, WAV, FLAC, M4A, etc.
- **Video** - MP4, MKV, AVI, MOV, etc.
- **Archives** - ZIP, TAR, RAR, 7Z, etc.
- **Code** - Source code and configuration files

## Interactive Setup

If configuration is missing, NoEntropy will prompt you interactively:

```bash
$ ./noentropy

📁 Download folder not configured.

Enter path to folder to organize (e.g., /home/user/Downloads):
Or press Enter to use default: /home/user/Downloads
Folder path:
> /home/user/Downloads

✓ Configuration saved to /home/user/.config/noentropy/config.toml
```

Configuration is automatically saved after interactive setup.

## Changing Configuration

### Changing Download Folder

Edit your configuration file and update the `download_folder` value:

```toml
download_folder = "/path/to/new/folder"
```

Or pass a path directly:

```bash
./noentropy /path/to/folder
./noentropy organize /path/to/folder
```

### Changing Categories

Edit your configuration file and update the `categories` array:

```toml
categories = ["Images", "Documents", "Installers", "Music", "Video", "Archives", "Code", "Misc"]
```

## Configuration Best Practices

1. **Backup your config** - Keep a copy of your configuration
2. **Use absolute paths** - Always specify absolute paths for `download_folder`
3. **Test changes** - Use `--dry-run` to preview results

## Next Steps

- [Usage Guide](USAGE.md) - Learn how to use NoEntropy
- [How It Works](HOW_IT_WORKS.md) - Understand the organization process
- [Troubleshooting](TROUBLESHOOTING.md) - Solve common configuration issues

---

[Back to Main README](../README.md)
