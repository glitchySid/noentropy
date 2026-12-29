# Development Guide

This guide is for developers who want to understand NoEntropy's codebase, contribute features, or extend functionality.

## Project Structure

NoEntropy is a Cargo workspace with modular crates:

```
noentropy/
├── .github/
│   └── workflows/
│       └── rust.yml              # CI/CD workflow
├── crates/
│   ├── noentropy-cli/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── args.rs           # Command-line argument definitions
│   │       ├── errors.rs         # CLI errors
│   │       ├── handlers/         # Organize and undo handlers
│   │       ├── lib.rs            # CLI exports
│   │       └── orchestrator.rs   # Organization orchestration
│   ├── noentropy-core/
│   │   └── src/
│   │       ├── error.rs          # Core error types
│   │       ├── models/           # Data models
│   │       └── path_utils.rs     # Path validation and normalization
│   ├── noentropy-files/
│   │   └── src/
│   │       ├── batch.rs          # File batch processing
│   │       ├── categorizer.rs    # Extension-based categorization
│   │       ├── detector.rs       # File type detection
│   │       ├── duplicate/        # Duplicate detection and deletion
│   │       ├── mover/            # File moving operations
│   │       └── undo/             # Undo file operations
│   ├── noentropy-settings/
│   │   └── src/
│   │       ├── config.rs         # Configuration management
│   │       └── prompt.rs         # Interactive configuration prompts
│   ├── noentropy-storage/
│   │   └── src/
│   │       ├── cache.rs          # Caching system
│   │       └── undo_log.rs       # Undo log management
│   └── noentropy-tui/
│       └── src/
│           ├── app.rs            # TUI application state
│           ├── events.rs         # TUI event handling
│           └── ui.rs             # TUI rendering
├── docs/                         # Documentation files
├── src/
│   └── main.rs                   # Application entry point
├── tests/                        # Integration tests
├── Cargo.toml                    # Workspace dependencies and metadata
├── config.example.toml           # Configuration template
└── README.md                     # Project overview
```

## Module Overview

### noentropy-cli
**Purpose**: Command-line interface and orchestration logic

- **args.rs**: Defines CLI arguments using `clap`
- **orchestrator.rs**: Coordinates file scanning, categorization, and moving
- **handlers/**: Organize and undo command handlers

### noentropy-core
**Purpose**: Shared data structures and utilities

- **models/**: Organization plan, file metadata, and move record structures
- **path_utils.rs**: Validates and normalizes user-provided paths
- **error.rs**: Shared error type

### noentropy-files
**Purpose**: File detection, categorization, moving, undo, and duplicate handling

- **batch.rs**: Collects files from a directory, optionally recursively
- **categorizer.rs**: Maps file extensions to categories
- **detector.rs**: Detects text files and file types
- **mover/**: Moves files to destination folders and records moves
- **undo/**: Reverses file moves, handles conflicts, and cleans empty directories
- **duplicate/**: Detects duplicate files and deletes them after confirmation

### noentropy-settings
**Purpose**: Configuration management

- **config.rs**: Loads and saves TOML configuration, manages config paths
- **prompt.rs**: Interactive setup for missing configuration

### noentropy-storage
**Purpose**: Persistent data layer

- **cache.rs**: JSON cache with expiry and entry limits
- **undo_log.rs**: Persists move records with a 30-day retention policy

### noentropy-tui
**Purpose**: Terminal User Interface using `ratatui`

- **app.rs**: TUI state machine and state management
- **events.rs**: Keyboard event loop and action handling
- **ui.rs**: Ratatui widgets and layouts

## Building and Testing

### Build in Debug Mode

```bash
cargo build
```

Binary location: `./target/debug/noentropy`

### Build in Release Mode

```bash
cargo build --release
```

Binary location: `./target/release/noentropy`

### Run Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

### Run with Debug Output

```bash
RUST_LOG=debug cargo run
```

### Run Clippy (Linting)

```bash
cargo clippy
```

Fix auto-fixable issues:

```bash
cargo clippy --fix
```

### Check Code

```bash
cargo check
```

### Format Code

```bash
cargo fmt
cargo fmt -- --check
```

## Key Dependencies

NoEntropy uses these main dependencies (see `Cargo.toml` for the full list):

- **clap**: Command-line argument parsing
- **tokio**: Async runtime
- **serde**: Serialization/deserialization
- **serde_json**: JSON parsing
- **toml**: TOML configuration parsing
- **directories**: Cross-platform directory paths
- **ratatui**: Terminal User Interface framework
- **crossterm**: Cross-platform terminal handling
- **colored**: Terminal output colors
- **walkdir**: Recursive directory traversal
- **rayon**: Parallel processing
- **blake3**: Content hashing for duplicate detection

## Development Workflow

### 1. Set Up Development Environment

```bash
git clone https://github.com/glitchySid/noentropy.git
cd noentropy
cargo build
cargo test
cargo clippy
```

### 2. Create Feature Branch

```bash
git checkout -b feature/your-feature-name
```

### 3. Make Changes

- Write code following Rust conventions
- Add tests for new functionality
- Update documentation as needed
- Run `cargo fmt` before committing

### 4. Test Changes

```bash
cargo test
cargo run -- --dry-run
cargo clippy
```

### 5. Commit and Push

```bash
git add .
git commit -m "Add feature: description"
git push origin feature/your-feature-name
```

### 6. Create Pull Request

- Go to GitHub and create a pull request
- Describe your changes clearly
- Reference any related issues
- Wait for review and feedback

## Code Style Guidelines

### Rust Conventions

- Follow standard Rust naming conventions
- Use `snake_case` for functions and variables
- Use `PascalCase` for types and traits
- Use `SCREAMING_SNAKE_CASE` for constants

### Documentation

- Add doc comments (`///`) for public APIs
- Explain complex logic with inline comments
- Update relevant documentation files

### Error Handling

- Use `Result` types for operations that can fail
- Provide meaningful error messages
- Avoid panicking in library code

### Testing

- Write unit tests for new functionality
- Test error cases and edge conditions
- Use descriptive test names

## Common Development Tasks

### Adding a New CLI Flag

1. Edit `crates/noentropy-cli/src/args.rs`
2. Add new field to `Args` or the relevant subcommand
3. Add clap attribute for the flag
4. Update `orchestrator.rs` or the relevant handler

### Adding a New TUI Feature

1. **State Management**: Update `crates/noentropy-tui/src/app.rs`
2. **Event Handling**: Update `crates/noentropy-tui/src/events.rs`
3. **UI Rendering**: Update `crates/noentropy-tui/src/ui.rs`
4. **Integration**: Connect TUI events to backend logic

### Adding a New File Type

1. Edit `crates/noentropy-files/src/categorizer.rs`
2. Add the extension to the relevant extension list
3. Add tests for the new file type

### Adding New Configuration Options

1. Edit `crates/noentropy-settings/src/config.rs`
2. Add field to `Config` struct
3. Update serialization/deserialization
4. Add validation if needed
5. Update `config.example.toml`
6. Update documentation

## Debugging Tips

### Enable Detailed Logging

```bash
RUST_LOG=debug cargo run
```

### Use Rust Backtrace

```bash
RUST_BACKTRACE=1 cargo run
```

Full backtrace:

```bash
RUST_BACKTRACE=full cargo run
```

### Debug Specific Modules

```bash
RUST_LOG=noentropy_tui=debug cargo run
RUST_LOG=noentropy_files=debug cargo run
RUST_LOG=noentropy_storage=debug cargo run
```

### Print Debugging

Use `dbg!()` macro for quick debugging:

```rust
dbg!(&some_variable);
```

## Performance Profiling

### Basic Timing

```bash
time cargo run --release
```

### CPU Profiling (Linux)

```bash
cargo install flamegraph
sudo cargo flamegraph
```

### Memory Profiling

```bash
cargo install cargo-instruments
cargo instruments -t Allocations
```

## Continuous Integration

NoEntropy uses GitHub Actions for CI/CD (see `.github/workflows/rust.yml`):

- Runs on push and pull requests
- Tests on Linux, macOS, and Windows
- Checks formatting, linting, and tests
- Builds release binaries

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md` (if exists)
3. Create git tag: `git tag v1.0.0`
4. Push tag: `git push origin v1.0.0`
5. GitHub Actions builds and publishes release

## Architecture Decisions

### Why Rust?

- Performance: Fast file operations
- Safety: Memory safety without garbage collection
- Ecosystem: Great libraries for CLI, filesystem, and terminal UI

### Why Extension-Based Categorization?

- Deterministic and offline
- Fast, with no external dependencies
- Predictable results for common file types

### Why TUI with ratatui?

- Interactive user experience without GUI dependencies
- Cross-platform terminal compatibility
- Real-time feedback and progress visualization
- Rich keyboard navigation and state management

### Why Dual Interface (TUI + CLI)?

- **TUI**: Interactive exploration and visual feedback
- **CLI**: Automation, scripting, and integration
- **Flexibility**: Users can choose their preferred interaction style

## Future Enhancements

Ideas for future development:

- [ ] GUI version (desktop application)
- [ ] Watch mode (automatic organization on file creation)
- [ ] Plugin system for custom organization rules
- [ ] Dry-run improvements with more detailed analysis
- [ ] Better conflict resolution strategies
- [ ] Multi-folder support

## Getting Help

- Read existing documentation
- Check GitHub issues for similar questions
- Ask in GitHub Discussions
- Contact maintainers

## Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Clap Documentation](https://docs.rs/clap/)
- [Serde Guide](https://serde.rs/)

---

[Back to Main README](../README.md) | [Contributing Guide](CONTRIBUTING.md)
