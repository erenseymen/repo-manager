//! Welcome/Setup dialog for first-time configuration.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk4 as gtk;
use gio::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use crate::preferences::PreferencesManager;

mod imp {
    use super::*;
    use std::cell::OnceCell;

    #[derive(Default)]
    pub struct WelcomeDialog {
        pub preferences: OnceCell<Rc<RefCell<PreferencesManager>>>,
        pub is_preferences: RefCell<bool>,
        pub selected_folder: RefCell<String>,
        pub selected_app_id: RefCell<String>,
        pub selected_app_name: RefCell<String>,
        pub folder_label: OnceCell<gtk::Label>,
        pub editor_label: OnceCell<gtk::Label>,
        pub app_icon: OnceCell<gtk::Image>,
        pub save_btn: OnceCell<gtk::Button>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WelcomeDialog {
        const NAME: &'static str = "RepoManagerWelcomeDialog";
        type Type = super::WelcomeDialog;
        type ParentType = adw::Dialog;
    }

    impl ObjectImpl for WelcomeDialog {
        fn signals() -> &'static [glib::subclass::Signal] {
            static SIGNALS: std::sync::OnceLock<Vec<glib::subclass::Signal>> =
                std::sync::OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![glib::subclass::Signal::builder("response")
                    .param_types([String::static_type()])
                    .build()]
            })
        }
    }
    impl WidgetImpl for WelcomeDialog {}
    impl AdwDialogImpl for WelcomeDialog {}
}

glib::wrapper! {
    pub struct WelcomeDialog(ObjectSubclass<imp::WelcomeDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl WelcomeDialog {
    pub fn new(preferences: Rc<RefCell<PreferencesManager>>, is_preferences: bool) -> Self {
        let dialog: Self = glib::Object::new();
        
        {
            let imp = dialog.imp();
            imp.preferences.set(preferences.clone()).unwrap();
            *imp.is_preferences.borrow_mut() = is_preferences;
            
            // Load current values
            let prefs = preferences.borrow();
            *imp.selected_folder.borrow_mut() = prefs.get_repo_folder().to_string();
            *imp.selected_app_id.borrow_mut() = prefs.get_code_editor().to_string();
        }
        
        dialog.setup_ui();
        dialog.load_current_values();
        
        dialog
    }

    fn setup_ui(&self) {
        let imp = self.imp();
        let is_preferences = *imp.is_preferences.borrow();

        self.set_title(if is_preferences {
            "Preferences"
        } else {
            "Welcome to Repo Manager"
        });
        self.set_content_width(500);
        self.set_content_height(450);

        // Main content box
        let main_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        self.set_child(Some(&main_box));

        // Header bar
        let header = adw::HeaderBar::new();
        header.set_show_end_title_buttons(false);
        header.set_show_start_title_buttons(false);

        // Cancel button
        let cancel_btn = gtk::Button::with_label("Cancel");
        let dialog_clone = self.clone();
        cancel_btn.connect_clicked(move |_| {
            dialog_clone.emit_by_name::<()>("response", &[&"cancel"]);
        });
        header.pack_start(&cancel_btn);

        // Save button
        let save_btn = gtk::Button::with_label("Save");
        save_btn.add_css_class("suggested-action");
        save_btn.set_sensitive(false);
        
        let dialog_clone = self.clone();
        save_btn.connect_clicked(move |_| {
            dialog_clone.on_save();
        });
        header.pack_end(&save_btn);
        imp.save_btn.set(save_btn).unwrap();

        main_box.append(&header);

        // Content with clamp for nice width
        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(450);
        clamp.set_margin_top(24);
        clamp.set_margin_bottom(24);
        clamp.set_margin_start(24);
        clamp.set_margin_end(24);
        main_box.append(&clamp);

        let content_box = gtk::Box::new(gtk::Orientation::Vertical, 24);
        clamp.set_child(Some(&content_box));

        if !is_preferences {
            // Welcome message
            let welcome_label = gtk::Label::new(None);
            welcome_label.set_markup(
                "<span size=\"large\" weight=\"bold\">Welcome!</span>\n\n\
                 Let's set up your repository manager.\n\
                 Please configure the following settings:",
            );
            welcome_label.set_justify(gtk::Justification::Center);
            welcome_label.set_wrap(true);
            content_box.append(&welcome_label);
        }

        // Preferences group
        let prefs_group = adw::PreferencesGroup::builder()
            .title("Settings")
            .build();
        content_box.append(&prefs_group);

        // Repository folder row
        let folder_row = adw::ActionRow::builder()
            .title("Repository Folder")
            .subtitle("Select the folder containing your repositories")
            .build();

        let folder_label = gtk::Label::new(Some("Not selected"));
        folder_label.add_css_class("dim-label");
        folder_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        folder_label.set_max_width_chars(20);
        imp.folder_label.set(folder_label.clone()).unwrap();

        let folder_btn = gtk::Button::from_icon_name("folder-symbolic");
        folder_btn.set_valign(gtk::Align::Center);
        folder_btn.add_css_class("flat");
        folder_btn.set_tooltip_text(Some("Browse for folder"));

        let dialog_clone = self.clone();
        folder_btn.connect_clicked(move |_| {
            dialog_clone.on_select_folder();
        });

        folder_row.add_suffix(&folder_label);
        folder_row.add_suffix(&folder_btn);
        folder_row.set_activatable_widget(Some(&folder_btn));
        prefs_group.add(&folder_row);

        // Code editor row
        let editor_row = adw::ActionRow::builder()
            .title("Code Editor")
            .subtitle("Select your preferred code editor")
            .build();

        // App icon
        let app_icon = gtk::Image::from_icon_name("application-x-executable-symbolic");
        app_icon.set_pixel_size(32);
        imp.app_icon.set(app_icon.clone()).unwrap();
        editor_row.add_prefix(&app_icon);

        let editor_label = gtk::Label::new(Some("Not selected"));
        editor_label.add_css_class("dim-label");
        editor_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        editor_label.set_max_width_chars(20);
        imp.editor_label.set(editor_label.clone()).unwrap();

        let editor_btn = gtk::Button::from_icon_name("view-more-symbolic");
        editor_btn.set_valign(gtk::Align::Center);
        editor_btn.add_css_class("flat");
        editor_btn.set_tooltip_text(Some("Choose application"));

        let dialog_clone = self.clone();
        editor_btn.connect_clicked(move |_| {
            dialog_clone.on_select_editor();
        });

        editor_row.add_suffix(&editor_label);
        editor_row.add_suffix(&editor_btn);
        editor_row.set_activatable_widget(Some(&editor_btn));
        prefs_group.add(&editor_row);
    }

    fn load_current_values(&self) {
        let imp = self.imp();
        let prefs = imp.preferences.get().unwrap().borrow();

        // Load folder
        let folder = prefs.get_repo_folder();
        if !folder.is_empty() {
            let folder_label = imp.folder_label.get().unwrap();
            if let Some(name) = PathBuf::from(folder).file_name().and_then(|n| n.to_str()) {
                folder_label.set_text(name);
            }
            folder_label.set_tooltip_text(Some(folder));
            folder_label.remove_css_class("dim-label");
        }

        // Load editor
        let app_id = prefs.get_code_editor();
        if !app_id.is_empty() {
            if let Some(app_info) = gio::DesktopAppInfo::new(app_id) {
                let editor_label = imp.editor_label.get().unwrap();
                let app_name = app_info.name();
                *imp.selected_app_name.borrow_mut() = app_name.to_string();
                editor_label.set_text(&app_name);
                editor_label.remove_css_class("dim-label");

                // Set icon
                if let Some(icon) = app_info.icon() {
                    imp.app_icon.get().unwrap().set_from_gicon(&icon);
                }
            } else {
                // If we can't get app info, just show the ID
                let editor_label = imp.editor_label.get().unwrap();
                editor_label.set_text(app_id);
                editor_label.remove_css_class("dim-label");
            }
        }

        drop(prefs);
        self.validate();
    }

    fn on_select_folder(&self) {
        let dialog = gtk::FileDialog::builder()
            .title("Select Repository Folder")
            .build();

        // Set initial folder if one is already selected
        let selected = self.imp().selected_folder.borrow().clone();
        if !selected.is_empty() {
            let initial = gio::File::for_path(&selected);
            dialog.set_initial_folder(Some(&initial));
        }

        let dialog_clone = self.clone();
        dialog.select_folder(
            self.root().and_downcast_ref::<gtk::Window>(),
            None::<&gio::Cancellable>,
            move |result| {
                if let Ok(folder) = result {
                    if let Some(path) = folder.path() {
                        dialog_clone.on_folder_selected(path);
                    }
                }
            },
        );
    }

    fn on_folder_selected(&self, path: PathBuf) {
        let imp = self.imp();
        let path_str = path.to_string_lossy().to_string();

        *imp.selected_folder.borrow_mut() = path_str.clone();

        let folder_label = imp.folder_label.get().unwrap();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            folder_label.set_text(name);
        }
        folder_label.set_tooltip_text(Some(&path_str));
        folder_label.remove_css_class("dim-label");

        self.validate();
    }

    fn on_select_editor(&self) {
        // Create a native app chooser dialog
        #[allow(deprecated)]
        let chooser_dialog = gtk::AppChooserDialog::for_content_type(
            self.root().and_downcast_ref::<gtk::Window>(),
            gtk::DialogFlags::MODAL,
            "inode/directory",
        );
        chooser_dialog.set_heading("Select Code Editor");

        // Get the app chooser widget to customize it
        if let Some(widget) = chooser_dialog.widget().downcast_ref::<gtk::AppChooserWidget>() {
            #[allow(deprecated)]
            {
                widget.set_show_all(true);
                widget.set_show_recommended(true);
                widget.set_show_other(true);
            }
        }

        let dialog_clone = self.clone();
        #[allow(deprecated)]
        chooser_dialog.connect_response(move |chooser, response| {
            if response == gtk::ResponseType::Ok {
                if let Some(app_info) = chooser.app_info() {
                    dialog_clone.on_editor_selected(&app_info);
                }
            }
            chooser.close();
        });

        chooser_dialog.present();
    }

    fn on_editor_selected(&self, app_info: &gio::AppInfo) {
        let imp = self.imp();

        if let Some(app_id) = app_info.id() {
            *imp.selected_app_id.borrow_mut() = app_id.to_string();
        }

        let app_name = app_info.name();
        *imp.selected_app_name.borrow_mut() = app_name.to_string();

        let editor_label = imp.editor_label.get().unwrap();
        editor_label.set_text(&app_name);
        editor_label.remove_css_class("dim-label");

        // Set icon
        if let Some(icon) = app_info.icon() {
            imp.app_icon.get().unwrap().set_from_gicon(&icon);
        }

        self.validate();
    }

    fn validate(&self) {
        let imp = self.imp();

        let folder = imp.selected_folder.borrow();
        let folder_valid = !folder.is_empty() && PathBuf::from(folder.as_str()).exists();
        drop(folder);

        let app_id = imp.selected_app_id.borrow();
        let editor_valid = !app_id.is_empty();
        drop(app_id);

        if let Some(save_btn) = imp.save_btn.get() {
            save_btn.set_sensitive(folder_valid && editor_valid);
        }
    }

    fn on_save(&self) {
        let imp = self.imp();

        let folder = imp.selected_folder.borrow().clone();
        let app_id = imp.selected_app_id.borrow().clone();

        {
            let mut prefs = imp.preferences.get().unwrap().borrow_mut();
            prefs.set_repo_folder(&folder);
            prefs.set_code_editor(&app_id);
        }

        self.emit_by_name::<()>("response", &[&"save"]);
    }

    pub fn connect_response<F: Fn(&Self, &str) + 'static>(&self, f: F) {
        self.connect_closure(
            "response",
            false,
            glib::closure_local!(move |dialog: &WelcomeDialog, response: &str| {
                f(dialog, response);
            }),
        );
    }
}
