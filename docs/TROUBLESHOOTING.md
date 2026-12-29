# Troubleshooting Guide

This guide helps you solve common issues you might encounter while using NoEntropy.

## Configuration Issues

### "Download folder not configured"

**Problem**: NoEntropy doesn't know which folder to organize.

**Solutions**:

1. **Interactive Setup**:
   - Run NoEntropy and it will prompt you for the folder path
   - It will suggest a default location based on your system

2. **Manual Configuration**:
   ```bash
   nano ~/.config/noentropy/config.toml
   ```

   Add or update:
   ```toml
   download_folder = "/path/to/your/Downloads"
   ```

**Important**: Use absolute paths, not relative paths (e.g., `/home/user/Downloads`, not `~/Downloads`).

---

### "Configuration file not found"

**Problem**: The configuration file doesn't exist or is in the wrong location.

**Expected Locations**:
- **Linux/macOS**: `~/.config/noentropy/config.toml`
- **Windows**: `C:\Users\<username>\AppData\Roaming\noentropy\config.toml`

**Solutions**:

1. **Create configuration directory**:
   ```bash
   mkdir -p ~/.config/noentropy
   ```

2. **Copy example configuration**:
   ```bash
   cp config.example.toml ~/.config/noentropy/config.toml
   ```

3. **Edit configuration**:
   ```bash
   nano ~/.config/noentropy/config.toml
   ```

---

## File Operation Issues

### "Failed to move file" or "Permission denied"

**Problem**: Cannot move files to destination folder.

**Solutions**:

1. **Check file permissions**:
   ```bash
   ls -la /path/to/file
   ```

2. **Check destination permissions**:
   ```bash
   ls -la /path/to/Downloads
   ```

3. **Fix permissions**:
   ```bash
   chmod 644 /path/to/file  # For files
   chmod 755 /path/to/directory  # For directories
   ```

4. **Run as appropriate user**:
   - Don't run as root unless necessary
   - Ensure you own the files and folder

5. **Check disk space**:
   ```bash
   df -h /path/to/Downloads
   ```

---

### "File not found" or "Source file doesn't exist"

**Problem**: Files were deleted or moved before organization completed.

**Solutions**:

1. **Verify files exist**:
   ```bash
   ls -la /path/to/Downloads
   ```

2. **Check if another process is moving files**:
   - Browser might be cleaning up
   - Another organization tool might be running
   - Antivirus might have quarantined files

3. **Use dry-run first**:
   ```bash
   ./noentropy --dry-run
   ```

---

### "Destination already exists" or "File conflict"

**Problem**: A file with the same name already exists at destination.

**Solutions**:

1. **Current behavior**: NoEntropy will skip the file to prevent overwrites

2. **Manual resolution**:
   - Rename the existing file
   - Delete the existing file if not needed
   - Run organization again

3. **Check for duplicates**:
   - You might have duplicate downloads
   - Use `noentropy duplicates`

---

### "No files could be categorized"

**Problem**: All files in the target folder have unknown extensions.

**Solutions**:

1. **Check file extensions**:
   ```bash
   ls -la /path/to/Downloads
   ```

2. Files with unknown extensions are skipped. NoEntropy categorizes by extension only.

---

## Undo Issues

### "No completed moves to undo"

**Problem**: Cannot undo because no undo history exists.

**Reasons**:

1. **No files have been organized yet**
   - Run organization first

2. **All moves already undone**
   - You've already undone the previous organization

3. **Undo log was deleted**
   - Check if `~/.config/noentropy/data/undo_log.json` exists

4. **Undo log expired**
   - Entries older than 30 days are automatically removed

**Solution**: Run organization to create new undo history.

---

### "Undo log not found"

**Problem**: The undo log file doesn't exist.

**Solutions**:

1. **Create data directory**:
   ```bash
   mkdir -p ~/.config/noentropy/data
   ```

2. **Run organization**:
   - This will create the undo log automatically

---

### "Skipping [file] - source already exists"

**Problem**: During undo, a file already exists at the original location.

**This is a safety feature**:
- NoEntropy won't overwrite existing files
- Prevents data loss

**Solutions**:

1. **Manual inspection**:
   - Check both source and destination files
   - Determine which one to keep
   - Manually resolve the conflict

2. **Rename existing file**:
   - Move or rename the file at source location
   - Run undo again

---

### "Failed to restore [file]"

**Problem**: Unable to move file back to original location during undo.

**Common causes**:

1. **Permission issues**: See "Permission denied" section above
2. **File deleted**: Destination file was deleted after organization
3. **Disk space**: Not enough space at source location

**Solution**: Check logs for the specific error, then address the underlying cause.

---

## Build and Development Issues

### "Rust not installed" or "cargo command not found"

**Problem**: Rust toolchain is not installed.

**Solution**:

Install Rust from official source:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then restart your terminal and try again.

---

### Build errors or compilation failures

**Problem**: Cannot build from source.

**Solutions**:

1. **Update Rust toolchain**:
   ```bash
   rustup update
   ```

2. **Clean build directory**:
   ```bash
   cargo clean
   cargo build --release
   ```

3. **Check Rust version**:
   ```bash
   rustc --version
   ```
   - Ensure you have Rust 2024 edition or later

4. **Check dependencies**:
   ```bash
   cargo update
   ```

---

## Platform-Specific Issues

### Linux/macOS: "Permission denied" when running binary

**Solution**:
```bash
chmod +x noentropy
```

---

### Windows: "Windows protected your PC" warning

**This is expected** for unsigned binaries.

**Solution**:
1. Click "More info"
2. Click "Run anyway"

Alternatively, build from source to avoid this warning.

---

### macOS: "noentropy cannot be opened because the developer cannot be verified"

**Solution**:

1. **First method** (Recommended):
   ```bash
   xattr -d com.apple.quarantine noentropy
   ```

2. **Alternative method**:
   - Right-click the binary
   - Select "Open"
   - Click "Open" in the dialog

---

## Getting More Help

If you've tried the solutions above and still have issues:

1. **Check GitHub Issues**: [https://github.com/glitchySid/noentropy/issues](https://github.com/glitchySid/noentropy/issues)
   - Someone might have reported the same issue
   - Solutions might already be available

2. **Create a new issue**:
   - Describe the problem clearly
   - Include error messages
   - Mention your OS and NoEntropy version
   - Describe steps to reproduce

3. **Join discussions**:
   - Check GitHub Discussions for community help
   - Share your use case and ask questions

## Debug Mode

For detailed error information, run with Rust backtrace:

```bash
RUST_BACKTRACE=1 ./noentropy
```

This provides detailed stack traces for debugging issues.

---

[Back to Main README](../README.md)
