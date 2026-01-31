# AGENTS.md

This document provides comprehensive guidelines for agentic coding assistants working on the `termtime` Rust project - a terminal-based timekeeping application with stopwatch, timer, and clock functionality.

## Project Overview

`termtime` is a terminal user interface (TUI) application built with:
- **ratatui**: Terminal UI framework
- **crossterm**: Cross-platform terminal manipulation
- **chrono**: Date and time handling
- **color-eyre**: Enhanced error handling and reporting
- **figlet-rs**: ASCII art text rendering
- **rodio**: Audio playback for timer alerts
- **serde/toml**: Configuration file support
- **strum**: Enum utilities and derives

## Build/Lint/Test Commands

### Core Build Commands
- `cargo build` - Compile the project in debug mode
- `cargo build --release` - Compile with optimizations for production
- `cargo run` - Build and run the application
- `cargo run --release` - Build and run in release mode

### Testing Commands
- `cargo test` - Run all unit and integration tests
- `cargo test <test_name>` - Run tests matching the specified pattern
- `cargo test --lib` - Run only library tests (unit tests)
- `cargo test --doc` - Run documentation tests
- `cargo test -- --nocapture` - Run tests with output capture disabled
- `cargo test -- --test-threads=1` - Run tests sequentially for debugging

### Code Quality Commands
- `cargo check` - Fast compilation check without building binaries
- `cargo clippy` - Run the Rust linter with additional style and correctness checks
- `cargo clippy --fix` - Automatically apply clippy suggestions where safe
- `cargo fmt` - Format code according to Rust style guidelines
- `cargo fmt --check` - Check if code is properly formatted

### Development Workflow
```bash
# Quick development cycle
cargo check && cargo clippy && cargo test

# Full quality check before commits
cargo fmt --check && cargo clippy && cargo test && cargo build --release
```

## Code Style Guidelines

### Error Handling
- Use `color_eyre::Result<()>` as the return type for main functions and methods that can fail
- Call `color_eyre::install()?` at the start of `main()` to enable enhanced error reporting
- Use `?` operator for error propagation in functions returning `Result`
- Prefer specific error types when appropriate, falling back to generic errors
- Use `.unwrap()` or `.expect("message")` only when absolutely certain the operation cannot fail

### Import Organization
```rust
// Standard library imports first
use std::{fs, io::BufReader, rc::Rc, thread, time::{Duration, Instant}};

// External crate imports alphabetically
use chrono::Local;
use color_eyre::{Result, owo_colors::OwoColorize};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use figlet_rs::FIGfont;
use ratatui::{DefaultTerminal, Frame, layout::{Constraint, Flex, Layout, Rect}, style::{Color, Style}, text::{Line, Span, Text}, widgets::{Block, List, ListDirection, Paragraph, Tabs}};
use rodio::{Decoder, OutputStream, source::Source};
use serde::Deserialize;
use strum::{Display, EnumIter, FromRepr, IntoEnumIterator};
```

### Struct and Enum Derives
- **Structs**: Use `#[derive(Debug, Default)]` for basic structs
- **Enums**: Use `#[derive(Clone, Debug, Copy, FromRepr)]` for enums with discriminant values
- Add additional derives as needed: `Display`, `EnumIter`, `Deserialize`, etc.
- Prefer `Copy` for small, cheap-to-copy types

### Naming Conventions
- **Functions/Methods**: `snake_case` (e.g., `parse_rgb_hex_to_color`, `handle_crossterm_events`)
- **Types/Structs/Enums**: `PascalCase` (e.g., `App`, `SelectedTab`, `Config`)
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Fields**: `snake_case` (e.g., `stopwatch_start`, `timer_input`)
- **Variables**: `snake_case` (e.g., `local`, `time_font`, `centered_area`)

### Documentation
- Use `///` for public API documentation comments
- Include parameter descriptions with `@param` or inline
- Document struct fields and enum variants when not self-explanatory
- Keep doc comments concise but informative

### Code Structure Patterns

#### Main Application Structure
```rust
#[derive(Debug)]
pub struct App {
    // Fields in logical order: config, state, UI state
    config: Config,
    running: bool,
    selected_tab: SelectedTab,
    // ... other fields
}

impl Default for App {
    fn default() -> Self {
        // Initialize with default values and config loading
    }
}

impl App {
    pub fn new() -> Self { Self::default() }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        // Main application loop
    }

    // Private methods for event handling, rendering, etc.
}
```

#### Event Handling
- Use `event::poll()` with a short timeout (e.g., 1ms) for responsive UI
- Handle key events in a dedicated method with pattern matching
- Separate concerns: input handling vs state updates vs rendering

#### TUI Rendering
- Use ratatui's `Layout` system for responsive layouts
- Center content using `Layout::horizontal/vertical` with `Flex::Center`
- Separate background rendering from content rendering
- Use `Frame::render_widget()` for widget composition

#### Configuration Handling
- Use XDG Base Directories for config file location
- Support TOML format with serde for serialization
- Provide sensible defaults via `Default` implementation
- Handle missing config files gracefully

### Testing Guidelines

#### Unit Tests
- Place tests in `#[cfg(test)]` modules at the bottom of files
- Test public APIs primarily, with private function testing as needed
- Use descriptive test names: `test_function_name_condition_expected_result`
- Test error conditions and edge cases

#### Integration Tests
- Place in `tests/` directory for full application testing
- Test end-to-end functionality and CLI interfaces
- Use temporary directories for file I/O testing

#### Test Organization
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rgb_hex_to_color_valid_hex() {
        // Test implementation
    }

    #[test]
    fn test_parse_rgb_hex_to_color_invalid_hex() {
        // Test error handling
    }
}
```

### Dependencies and Libraries

#### Core Dependencies
- **ratatui**: Follow the init/restore pattern - call `ratatui::init()` before creating terminal, `ratatui::restore()` after
- **crossterm**: Use `event::poll()` with timeout for non-blocking event handling
- **chrono**: Prefer `Local::now()` for user-facing times, `Utc::now()` for internal timestamps
- **color-eyre**: Install once in main, use `Result<()>` return types consistently

#### Audio Handling
- Use `rodio::OutputStreamBuilder::open_default_stream()` for audio output
- Wrap audio operations in threads to avoid blocking the UI
- Handle audio initialization failures gracefully

#### Configuration
- Use `xdg::BaseDirectories` for cross-platform config directory detection
- Default config location: `~/.config/termtime.toml` (Linux/macOS) or `%APPDATA%\termtime.toml` (Windows)
- Support hex color codes for customization

### File Organization

#### Source Code Structure
```
src/
├── main.rs          # Application entry point and main logic
└── resources/       # Static assets (fonts, audio files)
    ├── *.flf        # FIGlet fonts for ASCII art
    └── *.mp3        # Audio alerts
```

#### Asset Management
- Store font files in `src/resources/` directory
- Use relative paths when loading assets
- Consider embedding small assets at compile time for distribution

### Performance Considerations

#### TUI Rendering
- Render only when necessary - avoid constant redraws
- Use efficient layout calculations
- Cache expensive operations (font rendering, calculations)

#### Event Loop
- Use short polling timeouts for responsiveness
- Avoid blocking operations in the main thread
- Spawn threads for audio playback and other I/O

#### Memory Management
- Use `Rc` for shared read-only data
- Prefer stack allocation for small, temporary data
- Clean up resources properly (threads, file handles)

### Security Best Practices

#### Input Validation
- Validate numeric inputs before parsing
- Sanitize file paths and user-provided strings
- Use safe parsing methods (`parse().unwrap_or(default)`)

#### Resource Handling
- Close file handles explicitly when done
- Handle thread panics gracefully
- Avoid unbounded resource allocation

#### Configuration Security
- Don't log sensitive configuration values
- Validate configuration values on load
- Provide secure defaults

### Development Workflow

#### Code Review Checklist
- [ ] Code compiles without warnings (`cargo check`)
- [ ] Linter passes (`cargo clippy`)
- [ ] Tests pass (`cargo test`)
- [ ] Code is formatted (`cargo fmt --check`)
- [ ] Public APIs are documented
- [ ] Error handling is appropriate
- [ ] No unsafe code without justification

#### Commit Guidelines
- Write clear, concise commit messages
- Group related changes together
- Test before committing
- Use conventional commit format when possible

### Troubleshooting

#### Common Issues
- **Terminal rendering issues**: Ensure proper init/restore of ratatui
- **Audio not playing**: Check system audio permissions and drivers
- **Config not loading**: Verify XDG directory permissions and TOML syntax
- **Performance issues**: Profile with `cargo flamegraph` or similar tools

#### Debug Tips
- Use `dbg!()` macro for temporary debugging output
- Enable verbose logging with `RUST_LOG=debug` environment variable
- Use `cargo expand` to see macro expansions
- Test with different terminal emulators