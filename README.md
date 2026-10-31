# Repo Manager

A fast, efficient GNOME application to manage and quickly open your code repositories.

**Now written in Rust for maximum performance!** 🦀

## Features

- **First-time Setup**: On first launch, configure your repository folder and preferred code editor
- **Native App Selection**: Uses GNOME's native app chooser to select any installed application
- **Repository List**: Displays all subdirectories in your repo folder as clickable buttons
- **Quick Open**: Click any repository to open it in your configured code editor
- **Git Detection**: Shows a special icon for directories that are git repositories
- **Preferences**: Change your settings anytime from the menu

## Performance

This Rust version provides:
- **Instant startup** - typically under 50ms
- **Minimal memory usage** - ~10MB RAM vs ~50MB for Python
- **Native GTK4/libadwaita** - no Python runtime overhead
- **Optimized release builds** with LTO and stripped binaries

## Requirements

- GTK 4.12+
- libadwaita 1.5+
- Rust 1.70+ (for building)

### Installing Dependencies

**Fedora:**
```bash
sudo dnf install gtk4-devel libadwaita-devel
```

**Ubuntu/Debian:**
```bash
sudo apt install libgtk-4-dev libadwaita-1-dev
```

**Arch Linux:**
```bash
sudo pacman -S gtk4 libadwaita
```

## Building

### Development build (faster compilation)
```bash
cargo build
```

### Release build (optimized for performance)
```bash
cargo build --release
```

## Running

### Development
```bash
cargo run
```

### Release (recommended)
```bash
cargo run --release
# Or run the binary directly:
./target/release/repo-manager
```

### Using the run script
```bash
./run.sh
```

## Configuration

On first launch, you'll be prompted to configure:

1. **Repository Folder**: The folder containing your code projects (e.g., `~/repos`, `~/Projects`)
2. **Code Editor**: Select any installed application from the native GNOME app chooser

## Preferences Storage

Preferences are stored in `~/.config/repo-manager/preferences.json`

**Note**: The preferences format is compatible with the legacy Python version.

## License

GPL-3.0
