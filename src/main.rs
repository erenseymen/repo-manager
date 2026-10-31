//! Repo Manager - A fast GNOME application to manage and quickly open your code repositories
//!
//! This is a Rust rewrite of the Python version for maximum performance and efficiency.

mod preferences;
mod main_window;
mod welcome_dialog;

use adw::prelude::*;
use gtk4 as gtk;
use adw::subclass::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use preferences::PreferencesManager;
use main_window::MainWindow;
use welcome_dialog::WelcomeDialog;

const APP_ID: &str = "com.github.repomanager";

/// Main application struct
mod imp {
    use super::*;
    use std::cell::OnceCell;

    #[derive(Default)]
    pub struct RepoManagerApp {
        pub preferences: OnceCell<Rc<RefCell<PreferencesManager>>>,
        pub main_window: RefCell<Option<MainWindow>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RepoManagerApp {
        const NAME: &'static str = "RepoManagerApp";
        type Type = super::RepoManagerApp;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for RepoManagerApp {}
    impl ApplicationImpl for RepoManagerApp {
        fn activate(&self) {
            let app = self.obj();
            
            // Initialize preferences if not already done
            let prefs = self.preferences.get_or_init(|| {
                Rc::new(RefCell::new(PreferencesManager::new()))
            });

            // Get or create main window
            let window = {
                let mut win_ref = self.main_window.borrow_mut();
                if win_ref.is_none() {
                    let window = MainWindow::new(&app, Rc::clone(prefs));
                    *win_ref = Some(window);
                }
                win_ref.as_ref().unwrap().clone()
            };

            window.present();

            // Check if first run (no preferences set)
            if !prefs.borrow().is_configured() {
                app.show_welcome_dialog(&window, false);
            }
        }
    }
    impl GtkApplicationImpl for RepoManagerApp {}
    impl AdwApplicationImpl for RepoManagerApp {}
}

glib::wrapper! {
    pub struct RepoManagerApp(ObjectSubclass<imp::RepoManagerApp>)
        @extends adw::Application, gtk::Application, gio::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl RepoManagerApp {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("application-id", APP_ID)
            .property("flags", gio::ApplicationFlags::FLAGS_NONE)
            .build()
    }

    pub fn preferences(&self) -> Rc<RefCell<PreferencesManager>> {
        Rc::clone(self.imp().preferences.get().unwrap())
    }

    pub fn main_window(&self) -> Option<MainWindow> {
        self.imp().main_window.borrow().clone()
    }

    pub fn show_welcome_dialog(&self, parent: &MainWindow, is_preferences: bool) {
        let prefs = self.preferences();
        let dialog = WelcomeDialog::new(prefs, is_preferences);
        
        // Clone references for the closure
        let window = parent.clone();
        
        dialog.connect_response(move |dlg, response| {
            if response == "save" {
                window.refresh_repos();
            }
            dlg.close();
        });
        
        dialog.present(Some(parent));
    }

    pub fn show_preferences(&self) {
        if let Some(window) = self.main_window() {
            self.show_welcome_dialog(&window, true);
        }
    }
}

impl Default for RepoManagerApp {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> glib::ExitCode {
    // Initialize GTK
    let app = RepoManagerApp::new();
    app.run()
}
