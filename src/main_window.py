"""
Main window for Repo Manager application.
Displays the list of repositories as clickable buttons.
"""

import gi
gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')

from gi.repository import Gtk, Adw, Gio, GLib
from pathlib import Path


class MainWindow(Adw.ApplicationWindow):
    """Main application window displaying repository list."""
    
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.app = kwargs.get('application')
        
        self._setup_ui()
        self.refresh_repos()
    
    def _setup_ui(self):
        """Set up the main window UI."""
        self.set_title('Repo Manager')
        self.set_default_size(400, 600)
        
        # Main layout
        main_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=0)
        self.set_content(main_box)
        
        # Header bar
        header = Adw.HeaderBar()
        
        # Menu button
        menu_btn = Gtk.MenuButton()
        menu_btn.set_icon_name('open-menu-symbolic')
        menu_btn.set_tooltip_text('Main Menu')
        
        # Create menu
        menu = Gio.Menu()
        menu.append('Preferences', 'app.preferences')
        menu.append('Refresh', 'app.refresh')
        menu.append('About', 'app.about')
        menu.append('Quit', 'app.quit')
        menu_btn.set_menu_model(menu)
        
        header.pack_end(menu_btn)
        
        # Refresh button in header
        refresh_btn = Gtk.Button(icon_name='view-refresh-symbolic')
        refresh_btn.set_tooltip_text('Refresh repository list')
        refresh_btn.connect('clicked', lambda b: self.refresh_repos())
        header.pack_start(refresh_btn)
        
        main_box.append(header)
        
        # Set up actions
        self._setup_actions()
        
        # Scrolled window for repo list
        scrolled = Gtk.ScrolledWindow()
        scrolled.set_vexpand(True)
        scrolled.set_hexpand(True)
        scrolled.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        main_box.append(scrolled)
        
        # Clamp for nice content width
        clamp = Adw.Clamp()
        clamp.set_maximum_size(600)
        clamp.set_margin_top(16)
        clamp.set_margin_bottom(16)
        clamp.set_margin_start(16)
        clamp.set_margin_end(16)
        scrolled.set_child(clamp)
        
        # Container for content (will switch between list and status)
        self.content_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        clamp.set_child(self.content_box)
        
        # Status page (shown when no repos or not configured)
        self.status_page = Adw.StatusPage()
        self.status_page.set_vexpand(True)
        
        # Repos list box
        self.repos_group = Adw.PreferencesGroup()
        self.repos_group.set_title('Repositories')
    
    def _setup_actions(self):
        """Set up application actions."""
        app = self.get_application()
        
        # Preferences action
        prefs_action = Gio.SimpleAction.new('preferences', None)
        prefs_action.connect('activate', lambda a, p: app.show_preferences())
        app.add_action(prefs_action)
        
        # Refresh action
        refresh_action = Gio.SimpleAction.new('refresh', None)
        refresh_action.connect('activate', lambda a, p: self.refresh_repos())
        app.add_action(refresh_action)
        
        # About action
        about_action = Gio.SimpleAction.new('about', None)
        about_action.connect('activate', self._show_about)
        app.add_action(about_action)
        
        # Quit action
        quit_action = Gio.SimpleAction.new('quit', None)
        quit_action.connect('activate', lambda a, p: app.quit())
        app.add_action(quit_action)
    
    def _show_about(self, action, param):
        """Show about dialog."""
        about = Adw.AboutDialog()
        about.set_application_name('Repo Manager')
        about.set_version('1.0.0')
        about.set_developer_name('User')
        about.set_comments('A simple GNOME app to manage and open repositories')
        about.set_license_type(Gtk.License.GPL_3_0)
        about.set_application_icon('folder-symbolic')
        about.present(self)
    
    def refresh_repos(self):
        """Refresh the repository list."""
        # Clear current content
        while self.content_box.get_first_child():
            self.content_box.remove(self.content_box.get_first_child())
        
        preferences = self.app.preferences
        
        # Check if configured
        if not preferences.is_configured():
            self._show_not_configured()
            return
        
        repo_folder = preferences.get_repo_folder()
        repos = self._get_repositories(repo_folder)
        
        if not repos:
            self._show_no_repos(repo_folder)
            return
        
        self._show_repos(repos)
    
    def _show_not_configured(self):
        """Show status when not configured."""
        status = Adw.StatusPage()
        status.set_icon_name('folder-symbolic')
        status.set_title('Welcome to Repo Manager')
        status.set_description('Configure your repository folder and code editor to get started.')
        
        setup_btn = Gtk.Button(label='Set Up Now')
        setup_btn.add_css_class('suggested-action')
        setup_btn.add_css_class('pill')
        setup_btn.set_halign(Gtk.Align.CENTER)
        setup_btn.connect('clicked', lambda b: self.app.show_preferences())
        
        status.set_child(setup_btn)
        self.content_box.append(status)
    
    def _show_no_repos(self, folder: str):
        """Show status when no repositories found."""
        status = Adw.StatusPage()
        status.set_icon_name('folder-open-symbolic')
        status.set_title('No Repositories Found')
        status.set_description(f'No subdirectories found in:\n{folder}')
        
        self.content_box.append(status)
    
    def _show_repos(self, repos: list):
        """Display the list of repositories."""
        # Create preferences group for repos
        group = Adw.PreferencesGroup()
        group.set_title(f'Repositories ({len(repos)})')
        group.set_description('Click to open in your code editor')
        
        for repo_path in repos:
            row = self._create_repo_row(repo_path)
            group.add(row)
        
        self.content_box.append(group)
    
    def _create_repo_row(self, repo_path: Path) -> Adw.ActionRow:
        """Create a row for a repository."""
        row = Adw.ActionRow()
        row.set_title(repo_path.name)
        row.set_subtitle(str(repo_path))
        row.set_activatable(True)
        row.add_css_class('repo-row')
        
        # Check if it's a git repo
        is_git = (repo_path / '.git').exists()
        
        # Icon based on whether it's a git repo
        icon_name = 'git-symbolic' if is_git else 'folder-symbolic'
        
        # Try to use git icon, fallback to folder
        try:
            icon = Gtk.Image.new_from_icon_name(icon_name)
        except Exception:
            icon = Gtk.Image.new_from_icon_name('folder-symbolic')
        
        row.add_prefix(icon)
        
        # Arrow indicator
        arrow = Gtk.Image.new_from_icon_name('go-next-symbolic')
        arrow.add_css_class('dim-label')
        row.add_suffix(arrow)
        
        # Connect click handler
        row.connect('activated', self._on_repo_clicked, repo_path)
        
        return row
    
    def _get_repositories(self, folder: str) -> list:
        """Get list of subdirectories (repositories) in the folder."""
        folder_path = Path(folder)
        
        if not folder_path.exists():
            return []
        
        repos = []
        try:
            for item in sorted(folder_path.iterdir()):
                if item.is_dir() and not item.name.startswith('.'):
                    repos.append(item)
        except PermissionError:
            pass
        
        return repos
    
    def _on_repo_clicked(self, row, repo_path: Path):
        """Handle repository click - open in code editor."""
        import subprocess
        import os
        
        app_id = self.app.preferences.get_code_editor()
        
        try:
            # Get the app info from the stored app ID
            app_info = Gio.DesktopAppInfo.new(app_id)
            if app_info:
                # Get the executable from the desktop file
                executable = app_info.get_executable()
                
                if executable:
                    # Create a clean environment, removing problematic variables
                    env = os.environ.copy()
                    # Remove corrupted Electron ozone platform hint if present
                    env.pop('ELECTRON_OZONE_PLATFORM_HINT', None)
                    
                    # Launch the app with the repo path as argument
                    subprocess.Popen(
                        [executable, str(repo_path)],
                        env=env,
                        start_new_session=True,
                        stdout=subprocess.DEVNULL,
                        stderr=subprocess.DEVNULL
                    )
                    
                    # Show toast notification
                    app_name = app_info.get_display_name()
                    toast = Adw.Toast.new(f'Opening {repo_path.name} in {app_name}...')
                    toast.set_timeout(2)
                    self._show_toast(toast)
                else:
                    raise Exception(f"No executable found for: {app_id}")
            else:
                raise Exception(f"Could not find app: {app_id}")
            
        except Exception as e:
            # Show error toast
            toast = Adw.Toast.new(f'Error: Could not open {repo_path.name}')
            toast.set_timeout(3)
            self._show_toast(toast)
    
    def _show_toast(self, toast: Adw.Toast):
        """Show a toast notification."""
        # Check if we have a toast overlay, if not, add one
        content = self.get_content()
        
        if not isinstance(content, Adw.ToastOverlay):
            overlay = Adw.ToastOverlay()
            self.set_content(overlay)
            overlay.set_child(content)
            overlay.add_toast(toast)
        else:
            content.add_toast(toast)
