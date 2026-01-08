# Repo Manager

A simple GNOME application to manage and quickly open your code repositories.

## Features

- **First-time Setup**: On first launch, configure your repository folder and preferred code editor
- **Native App Selection**: Uses GNOME's native app chooser to select any installed application
- **Repository List**: Displays all subdirectories in your repo folder as clickable buttons
- **Quick Open**: Click any repository to open it in your configured code editor
- **Git Detection**: Shows a special icon for directories that are git repositories
- **Preferences**: Change your settings anytime from the menu

## Requirements

- Python 3.8+
- GTK 4
- libadwaita 1.0+
- PyGObject

### Installing Dependencies

**Fedora:**
```bash
sudo dnf install python3 gtk4 libadwaita python3-gobject
```

**Ubuntu/Debian:**
```bash
sudo apt install python3 gir1.2-gtk-4.0 gir1.2-adw-1 python3-gi
```

**Arch Linux:**
```bash
sudo pacman -S python gtk4 libadwaita python-gobject
```

## Running

```bash
./run.sh
```

Or directly:

```bash
cd src && python3 main.py
```

## Configuration

On first launch, you'll be prompted to configure:

1. **Repository Folder**: The folder containing your code projects (e.g., `~/repos`, `~/Projects`)
2. **Code Editor**: Select any installed application from the native GNOME app chooser

## Preferences Storage

Preferences are stored in `~/.config/repo-manager/preferences.json`

## License

GPL-3.0
