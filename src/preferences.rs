//! Preferences manager for Repo Manager application.
//! Stores user preferences like repo folder and code editor.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// User preferences structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Preferences {
    #[serde(default)]
    pub repo_folder: String,
    #[serde(default)]
    pub code_editor: String,
}

/// Manages application preferences stored in a JSON file
#[derive(Debug)]
pub struct PreferencesManager {
    config_dir: PathBuf,
    config_file: PathBuf,
    preferences: Preferences,
}

impl PreferencesManager {
    /// Create a new PreferencesManager and load existing preferences
    pub fn new() -> Self {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("repo-manager");
        let config_file = config_dir.join("preferences.json");
        
        let preferences = Self::load_preferences(&config_file);
        
        Self {
            config_dir,
            config_file,
            preferences,
        }
    }

    /// Load preferences from the config file
    fn load_preferences(config_file: &PathBuf) -> Preferences {
        if config_file.exists() {
            match fs::read_to_string(config_file) {
                Ok(contents) => {
                    serde_json::from_str(&contents).unwrap_or_default()
                }
                Err(_) => Preferences::default(),
            }
        } else {
            Preferences::default()
        }
    }

    /// Save preferences to the config file
    fn save_preferences(&self) {
        // Create config directory if it doesn't exist
        if let Err(e) = fs::create_dir_all(&self.config_dir) {
            eprintln!("Failed to create config directory: {}", e);
            return;
        }

        match serde_json::to_string_pretty(&self.preferences) {
            Ok(json) => {
                if let Err(e) = fs::write(&self.config_file, json) {
                    eprintln!("Failed to save preferences: {}", e);
                }
            }
            Err(e) => {
                eprintln!("Failed to serialize preferences: {}", e);
            }
        }
    }

    /// Check if the application has been configured
    #[inline]
    pub fn is_configured(&self) -> bool {
        !self.preferences.repo_folder.is_empty() && !self.preferences.code_editor.is_empty()
    }

    /// Get the configured repository folder path
    #[inline]
    pub fn get_repo_folder(&self) -> &str {
        &self.preferences.repo_folder
    }

    /// Set the repository folder path
    pub fn set_repo_folder(&mut self, path: &str) {
        self.preferences.repo_folder = path.to_string();
        self.save_preferences();
    }

    /// Get the configured code editor app ID
    #[inline]
    pub fn get_code_editor(&self) -> &str {
        &self.preferences.code_editor
    }

    /// Set the code editor app ID
    pub fn set_code_editor(&mut self, editor: &str) {
        self.preferences.code_editor = editor.to_string();
        self.save_preferences();
    }

    /// Get a clone of all preferences
    #[inline]
    pub fn get_all(&self) -> Preferences {
        self.preferences.clone()
    }
}

impl Default for PreferencesManager {
    fn default() -> Self {
        Self::new()
    }
}
