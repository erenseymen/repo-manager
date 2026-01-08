"""
Welcome/Setup dialog for first-time configuration.
"""

import gi
gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')

from gi.repository import Gtk, Adw, Gio, GObject
from pathlib import Path


class WelcomeDialog(Adw.Dialog):
    """Dialog for configuring application preferences."""
    
    __gsignals__ = {
        'response': (GObject.SignalFlags.RUN_FIRST, None, (str,)),
    }
    
    def __init__(self, parent, preferences, is_preferences=False):
        super().__init__()
        self.preferences = preferences
        self.is_preferences = is_preferences
        self._selected_folder = preferences.get_repo_folder()
        self._selected_app_id = preferences.get_code_editor()
        self._selected_app_name = ''
        
        self._setup_ui()
        self._load_current_values()
    
    def _setup_ui(self):
        """Set up the dialog UI."""
        self.set_title('Preferences' if self.is_preferences else 'Welcome to Repo Manager')
        self.set_content_width(500)
        self.set_content_height(450)
        
        # Main content box
        main_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=0)
        self.set_child(main_box)
        
        # Header bar
        header = Adw.HeaderBar()
        header.set_show_end_title_buttons(False)
        header.set_show_start_title_buttons(False)
        
        # Cancel button
        cancel_btn = Gtk.Button(label='Cancel')
        cancel_btn.connect('clicked', self._on_cancel)
        header.pack_start(cancel_btn)
        
        # Save button
        self.save_btn = Gtk.Button(label='Save')
        self.save_btn.add_css_class('suggested-action')
        self.save_btn.connect('clicked', self._on_save)
        self.save_btn.set_sensitive(False)
        header.pack_end(self.save_btn)
        
        main_box.append(header)
        
        # Content with clamp for nice width
        clamp = Adw.Clamp()
        clamp.set_maximum_size(450)
        clamp.set_margin_top(24)
        clamp.set_margin_bottom(24)
        clamp.set_margin_start(24)
        clamp.set_margin_end(24)
        main_box.append(clamp)
        
        content_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=24)
        clamp.set_child(content_box)
        
        if not self.is_preferences:
            # Welcome message
            welcome_label = Gtk.Label()
            welcome_label.set_markup(
                '<span size="large" weight="bold">Welcome!</span>\n\n'
                'Let\'s set up your repository manager.\n'
                'Please configure the following settings:'
            )
            welcome_label.set_justify(Gtk.Justification.CENTER)
            welcome_label.set_wrap(True)
            content_box.append(welcome_label)
        
        # Preferences group
        prefs_group = Adw.PreferencesGroup()
        prefs_group.set_title('Settings')
        content_box.append(prefs_group)
        
        # Repository folder row
        self.folder_row = Adw.ActionRow()
        self.folder_row.set_title('Repository Folder')
        self.folder_row.set_subtitle('Select the folder containing your repositories')
        
        self.folder_label = Gtk.Label(label='Not selected')
        self.folder_label.add_css_class('dim-label')
        self.folder_label.set_ellipsize(3)  # PANGO_ELLIPSIZE_END
        self.folder_label.set_max_width_chars(20)
        
        folder_btn = Gtk.Button(icon_name='folder-symbolic')
        folder_btn.set_valign(Gtk.Align.CENTER)
        folder_btn.add_css_class('flat')
        folder_btn.connect('clicked', self._on_select_folder)
        folder_btn.set_tooltip_text('Browse for folder')
        
        self.folder_row.add_suffix(self.folder_label)
        self.folder_row.add_suffix(folder_btn)
        self.folder_row.set_activatable_widget(folder_btn)
        prefs_group.add(self.folder_row)
        
        # Code editor row - using native app chooser
        self.editor_row = Adw.ActionRow()
        self.editor_row.set_title('Code Editor')
        self.editor_row.set_subtitle('Select your preferred code editor')
        
        # App icon (will be updated when app is selected)
        self.app_icon = Gtk.Image.new_from_icon_name('application-x-executable-symbolic')
        self.app_icon.set_pixel_size(32)
        self.editor_row.add_prefix(self.app_icon)
        
        self.editor_label = Gtk.Label(label='Not selected')
        self.editor_label.add_css_class('dim-label')
        self.editor_label.set_ellipsize(3)
        self.editor_label.set_max_width_chars(20)
        
        editor_btn = Gtk.Button(icon_name='view-more-symbolic')
        editor_btn.set_valign(Gtk.Align.CENTER)
        editor_btn.add_css_class('flat')
        editor_btn.connect('clicked', self._on_select_editor)
        editor_btn.set_tooltip_text('Choose application')
        
        self.editor_row.add_suffix(self.editor_label)
        self.editor_row.add_suffix(editor_btn)
        self.editor_row.set_activatable_widget(editor_btn)
        prefs_group.add(self.editor_row)
    
    def _load_current_values(self):
        """Load current preference values into the UI."""
        # Load folder
        folder = self.preferences.get_repo_folder()
        if folder:
            self._selected_folder = folder
            self.folder_label.set_text(Path(folder).name)
            self.folder_label.set_tooltip_text(folder)
            self.folder_label.remove_css_class('dim-label')
        
        # Load editor
        app_id = self.preferences.get_code_editor()
        if app_id:
            self._selected_app_id = app_id
            # Try to get app info for display
            try:
                app_info = Gio.DesktopAppInfo.new(app_id)
                if app_info:
                    self._selected_app_name = app_info.get_display_name()
                    self.editor_label.set_text(self._selected_app_name)
                    self.editor_label.remove_css_class('dim-label')
                    
                    # Set icon
                    icon = app_info.get_icon()
                    if icon:
                        self.app_icon.set_from_gicon(icon)
            except Exception:
                # If we can't get app info, just show the ID
                self.editor_label.set_text(app_id)
                self.editor_label.remove_css_class('dim-label')
        
        self._validate()
    
    def _on_select_folder(self, button):
        """Open folder chooser dialog."""
        dialog = Gtk.FileDialog()
        dialog.set_title('Select Repository Folder')
        
        # Set initial folder if one is already selected
        if self._selected_folder:
            initial = Gio.File.new_for_path(self._selected_folder)
            dialog.set_initial_folder(initial)
        
        dialog.select_folder(self.get_root(), None, self._on_folder_selected)
    
    def _on_folder_selected(self, dialog, result):
        """Handle folder selection result."""
        try:
            folder = dialog.select_folder_finish(result)
            if folder:
                path = folder.get_path()
                self._selected_folder = path
                self.folder_label.set_text(Path(path).name)
                self.folder_label.set_tooltip_text(path)
                self.folder_label.remove_css_class('dim-label')
                self._validate()
        except Exception:
            pass  # User cancelled
    
    def _on_select_editor(self, button):
        """Open application chooser dialog."""
        # Create a native app chooser dialog
        chooser_dialog = Gtk.AppChooserDialog.new_for_content_type(
            self.get_root(),
            Gtk.DialogFlags.MODAL,
            'inode/directory'  # Content type for directories
        )
        chooser_dialog.set_heading('Select Code Editor')
        
        # Get the app chooser widget to customize it
        chooser_widget = chooser_dialog.get_widget()
        chooser_widget.set_show_all(True)  # Show all apps, not just recommended
        chooser_widget.set_show_recommended(True)
        chooser_widget.set_show_other(True)
        
        chooser_dialog.connect('response', self._on_editor_dialog_response)
        chooser_dialog.present()
    
    def _on_editor_dialog_response(self, dialog, response):
        """Handle app chooser dialog response."""
        if response == Gtk.ResponseType.OK:
            app_info = dialog.get_app_info()
            if app_info:
                self._selected_app_id = app_info.get_id()
                self._selected_app_name = app_info.get_display_name()
                
                self.editor_label.set_text(self._selected_app_name)
                self.editor_label.remove_css_class('dim-label')
                
                # Set icon
                icon = app_info.get_icon()
                if icon:
                    self.app_icon.set_from_gicon(icon)
                
                self._validate()
        
        dialog.destroy()
    
    def _validate(self):
        """Validate the form and enable/disable save button."""
        folder_valid = bool(self._selected_folder and Path(self._selected_folder).exists())
        editor_valid = bool(self._selected_app_id)
        
        self.save_btn.set_sensitive(folder_valid and editor_valid)
    
    def _on_cancel(self, button):
        """Handle cancel button click."""
        self.emit('response', 'cancel')
    
    def _on_save(self, button):
        """Handle save button click."""
        self.preferences.set_repo_folder(self._selected_folder)
        self.preferences.set_code_editor(self._selected_app_id)
        self.emit('response', 'save')
