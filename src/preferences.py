"""
Preferences manager for Repo Manager application.
Stores user preferences like repo folder and code editor.
"""

import json
from pathlib import Path
from gi.repository import GLib


class PreferencesManager:
    """Manages application preferences stored in a JSON file."""
    
    def __init__(self):
        self._config_dir = Path(GLib.get_user_config_dir()) / 'repo-manager'
        self._config_file = self._config_dir / 'preferences.json'
        self._preferences = self._load_preferences()
    
    def _load_preferences(self) -> dict:
        """Load preferences from the config file."""
        if self._config_file.exists():
            try:
                with open(self._config_file, 'r') as f:
                    return json.load(f)
            except (json.JSONDecodeError, IOError):
                return {}
        return {}
    
    def _save_preferences(self):
        """Save preferences to the config file."""
        self._config_dir.mkdir(parents=True, exist_ok=True)
        with open(self._config_file, 'w') as f:
            json.dump(self._preferences, f, indent=2)
    
    def is_configured(self) -> bool:
        """Check if the application has been configured."""
        return bool(self.get_repo_folder() and self.get_code_editor())
    
    def get_repo_folder(self) -> str:
        """Get the configured repository folder path."""
        return self._preferences.get('repo_folder', '')
    
    def set_repo_folder(self, path: str):
        """Set the repository folder path."""
        self._preferences['repo_folder'] = path
        self._save_preferences()
    
    def get_code_editor(self) -> str:
        """Get the configured code editor command."""
        return self._preferences.get('code_editor', '')
    
    def set_code_editor(self, editor: str):
        """Set the code editor command."""
        self._preferences['code_editor'] = editor
        self._save_preferences()
    
    def get_all(self) -> dict:
        """Get all preferences."""
        return self._preferences.copy()
