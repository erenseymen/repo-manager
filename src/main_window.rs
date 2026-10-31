//! Main window for Repo Manager application.
//! Displays the list of repositories as clickable buttons.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk4 as gtk;
use gio::prelude::*;
use std::cell::OnceCell;
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

use crate::preferences::PreferencesManager;
use crate::RepoManagerApp;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct MainWindow {
        pub preferences: OnceCell<Rc<RefCell<PreferencesManager>>>,
        pub content_box: OnceCell<gtk::Box>,
        pub toast_overlay: OnceCell<adw::ToastOverlay>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MainWindow {
        const NAME: &'static str = "RepoManagerMainWindow";
        type Type = super::MainWindow;
        type ParentType = adw::ApplicationWindow;
    }

    impl ObjectImpl for MainWindow {}
    impl WidgetImpl for MainWindow {}
    impl WindowImpl for MainWindow {}
    impl ApplicationWindowImpl for MainWindow {}
    impl AdwApplicationWindowImpl for MainWindow {}
}

glib::wrapper! {
    pub struct MainWindow(ObjectSubclass<imp::MainWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl MainWindow {
    pub fn new(app: &RepoManagerApp, preferences: Rc<RefCell<PreferencesManager>>) -> Self {
        let window: Self = glib::Object::builder()
            .property("application", app)
            .build();
        
        window.imp().preferences.set(preferences).unwrap();
        window.setup_ui(app);
        window.refresh_repos();
        
        window
    }

    fn setup_ui(&self, app: &RepoManagerApp) {
        self.set_title(Some("Repo Manager"));
        self.set_default_size(400, 600);

        // Main layout
        let main_box = gtk::Box::new(gtk::Orientation::Vertical, 0);

        // Toast overlay for notifications
        let toast_overlay = adw::ToastOverlay::new();
        self.set_content(Some(&toast_overlay));
        toast_overlay.set_child(Some(&main_box));
        self.imp().toast_overlay.set(toast_overlay).unwrap();

        // Header bar
        let header = adw::HeaderBar::new();

        // Menu button
        let menu_btn = gtk::MenuButton::new();
        menu_btn.set_icon_name("open-menu-symbolic");
        menu_btn.set_tooltip_text(Some("Main Menu"));

        // Create menu
        let menu = gio::Menu::new();
        menu.append(Some("Preferences"), Some("app.preferences"));
        menu.append(Some("Refresh"), Some("app.refresh"));
        menu.append(Some("About"), Some("app.about"));
        menu.append(Some("Quit"), Some("app.quit"));
        menu_btn.set_menu_model(Some(&menu));

        header.pack_end(&menu_btn);

        // Refresh button in header
        let refresh_btn = gtk::Button::from_icon_name("view-refresh-symbolic");
        refresh_btn.set_tooltip_text(Some("Refresh repository list"));
        let window_clone = self.clone();
        refresh_btn.connect_clicked(move |_| {
            window_clone.refresh_repos();
        });
        header.pack_start(&refresh_btn);

        main_box.append(&header);

        // Set up actions
        self.setup_actions(app);

        // Scrolled window for repo list
        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_vexpand(true);
        scrolled.set_hexpand(true);
        scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        main_box.append(&scrolled);

        // Clamp for nice content width
        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(600);
        clamp.set_margin_top(16);
        clamp.set_margin_bottom(16);
        clamp.set_margin_start(16);
        clamp.set_margin_end(16);
        scrolled.set_child(Some(&clamp));

        // Container for content
        let content_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
        clamp.set_child(Some(&content_box));
        self.imp().content_box.set(content_box).unwrap();
    }

    fn setup_actions(&self, app: &RepoManagerApp) {
        // Preferences action
        let prefs_action = gio::SimpleAction::new("preferences", None);
        let app_clone = app.clone();
        prefs_action.connect_activate(move |_, _| {
            app_clone.show_preferences();
        });
        app.add_action(&prefs_action);

        // Refresh action
        let refresh_action = gio::SimpleAction::new("refresh", None);
        let window_clone = self.clone();
        refresh_action.connect_activate(move |_, _| {
            window_clone.refresh_repos();
        });
        app.add_action(&refresh_action);

        // About action
        let about_action = gio::SimpleAction::new("about", None);
        let window_clone = self.clone();
        about_action.connect_activate(move |_, _| {
            window_clone.show_about();
        });
        app.add_action(&about_action);

        // Quit action
        let quit_action = gio::SimpleAction::new("quit", None);
        let app_clone = app.clone();
        quit_action.connect_activate(move |_, _| {
            app_clone.quit();
        });
        app.add_action(&quit_action);
    }

    fn show_about(&self) {
        let about = adw::AboutWindow::builder()
            .application_name("Repo Manager")
            .version("1.0.0")
            .developer_name("User")
            .comments("A fast GNOME app to manage and open repositories")
            .license_type(gtk::License::Gpl30)
            .application_icon("folder-symbolic")
            .transient_for(self)
            .modal(true)
            .build();
        about.present();
    }

    pub fn refresh_repos(&self) {
        let content_box = self.imp().content_box.get().unwrap();

        // Clear current content
        while let Some(child) = content_box.first_child() {
            content_box.remove(&child);
        }

        let prefs = self.imp().preferences.get().unwrap().borrow();

        // Check if configured
        if !prefs.is_configured() {
            drop(prefs);
            self.show_not_configured();
            return;
        }

        let repo_folder = prefs.get_repo_folder().to_string();
        drop(prefs);

        let repos = self.get_repositories(&repo_folder);

        if repos.is_empty() {
            self.show_no_repos(&repo_folder);
            return;
        }

        self.show_repos(&repos);
    }

    fn show_not_configured(&self) {
        let content_box = self.imp().content_box.get().unwrap();

        let status = adw::StatusPage::builder()
            .icon_name("folder-symbolic")
            .title("Welcome to Repo Manager")
            .description("Configure your repository folder and code editor to get started.")
            .vexpand(true)
            .build();

        let setup_btn = gtk::Button::with_label("Set Up Now");
        setup_btn.add_css_class("suggested-action");
        setup_btn.add_css_class("pill");
        setup_btn.set_halign(gtk::Align::Center);

        let window = self.clone();
        setup_btn.connect_clicked(move |_| {
            if let Some(app) = window.application() {
                if let Some(app) = app.downcast_ref::<RepoManagerApp>() {
                    app.show_preferences();
                }
            }
        });

        status.set_child(Some(&setup_btn));
        content_box.append(&status);
    }

    fn show_no_repos(&self, folder: &str) {
        let content_box = self.imp().content_box.get().unwrap();

        let status = adw::StatusPage::builder()
            .icon_name("folder-open-symbolic")
            .title("No Repositories Found")
            .description(&format!("No subdirectories found in:\n{}", folder))
            .build();

        content_box.append(&status);
    }

    fn show_repos(&self, repos: &[PathBuf]) {
        let content_box = self.imp().content_box.get().unwrap();

        let group = adw::PreferencesGroup::builder()
            .title(&format!("Repositories ({})", repos.len()))
            .description("Click to open in your code editor")
            .build();

        for repo_path in repos {
            let row = self.create_repo_row(repo_path);
            group.add(&row);
        }

        content_box.append(&group);
    }

    fn create_repo_row(&self, repo_path: &PathBuf) -> adw::ActionRow {
        let repo_name = repo_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown");

        let row = adw::ActionRow::builder()
            .title(repo_name)
            .subtitle(repo_path.to_string_lossy().as_ref())
            .activatable(true)
            .build();
        row.add_css_class("repo-row");

        // Check if it's a git repo
        let is_git = repo_path.join(".git").exists();

        // Icon based on whether it's a git repo
        let icon_name = if is_git { "git-symbolic" } else { "folder-symbolic" };
        let icon = gtk::Image::from_icon_name(icon_name);
        row.add_prefix(&icon);

        // Arrow indicator
        let arrow = gtk::Image::from_icon_name("go-next-symbolic");
        arrow.add_css_class("dim-label");
        row.add_suffix(&arrow);

        // Connect click handler
        let window = self.clone();
        let path = repo_path.clone();
        row.connect_activated(move |_| {
            window.on_repo_clicked(&path);
        });

        row
    }

    fn get_repositories(&self, folder: &str) -> Vec<PathBuf> {
        let folder_path = PathBuf::from(folder);

        if !folder_path.exists() {
            return Vec::new();
        }

        let mut repos = Vec::new();

        if let Ok(entries) = std::fs::read_dir(&folder_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        if !name.starts_with('.') {
                            repos.push(path);
                        }
                    }
                }
            }
        }

        // Sort alphabetically
        repos.sort_by(|a, b| {
            a.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase()
                .cmp(
                    &b.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_lowercase(),
                )
        });

        repos
    }

    fn on_repo_clicked(&self, repo_path: &PathBuf) {
        let prefs = self.imp().preferences.get().unwrap().borrow();
        let app_id = prefs.get_code_editor().to_string();
        drop(prefs);

        // Get the app info from the stored app ID
        let app_info = gio::DesktopAppInfo::new(&app_id);

        match app_info {
            Some(info) => {
                let executable = info.executable();
                if !executable.as_os_str().is_empty() {
                    let exe_str = executable.to_string_lossy().to_string();
                    
                    // Spawn the editor in a separate process
                    match Command::new(&exe_str)
                        .arg(repo_path.as_os_str())
                        .env_remove("ELECTRON_OZONE_PLATFORM_HINT")
                        .spawn()
                    {
                        Ok(_) => {
                            let app_name = info.name();
                            let repo_name = repo_path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("repository");
                            self.show_toast(&format!("Opening {} in {}...", repo_name, app_name));
                        }
                        Err(e) => {
                            self.show_toast(&format!("Error: {}", e));
                        }
                    }
                } else {
                    self.show_toast(&format!("No executable found for: {}", app_id));
                }
            }
            None => {
                self.show_toast(&format!("Could not find app: {}", app_id));
            }
        }
    }

    fn show_toast(&self, message: &str) {
        if let Some(overlay) = self.imp().toast_overlay.get() {
            let toast = adw::Toast::new(message);
            toast.set_timeout(2);
            overlay.add_toast(toast);
        }
    }
}
