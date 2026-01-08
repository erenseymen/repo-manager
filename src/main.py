#!/usr/bin/env python3
"""
Repo Manager - A simple GNOME app to manage and open repositories
"""

import sys
import gi

gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')

from gi.repository import Gtk, Adw, Gio, GLib
from pathlib import Path

from preferences import PreferencesManager
from welcome_dialog import WelcomeDialog
from main_window import MainWindow


class RepoManagerApp(Adw.Application):
    """Main application class for Repo Manager."""
    
    def __init__(self):
        super().__init__(
            application_id='com.github.repomanager',
            flags=Gio.ApplicationFlags.FLAGS_NONE
        )
        self.preferences = PreferencesManager()
        self.main_window = None
    
    def do_activate(self):
        """Called when the application is activated."""
        if self.main_window is None:
            self.main_window = MainWindow(application=self)
        
        self.main_window.present()
        
        # Check if first run (no preferences set)
        if not self.preferences.is_configured():
            self._show_welcome_dialog()
    
    def _show_welcome_dialog(self):
        """Show the welcome/setup dialog for first-time users."""
        dialog = WelcomeDialog(self.main_window, self.preferences)
        dialog.connect('response', self._on_welcome_response)
        dialog.present()
    
    def _on_welcome_response(self, dialog, response):
        """Handle welcome dialog response."""
        if response == 'save':
            # Refresh the main window to show repos
            self.main_window.refresh_repos()
        dialog.close()
    
    def show_preferences(self):
        """Show the preferences dialog."""
        dialog = WelcomeDialog(self.main_window, self.preferences, is_preferences=True)
        dialog.connect('response', self._on_welcome_response)
        dialog.present()


def main():
    """Application entry point."""
    app = RepoManagerApp()
    return app.run(sys.argv)


if __name__ == '__main__':
    sys.exit(main())
