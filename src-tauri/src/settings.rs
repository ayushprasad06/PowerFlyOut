use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub shortcut: String,
    pub default_action: String,
    pub extra_responsiveness: bool,
    pub launch_at_startup: bool,
    pub confirm_shutdown: bool,
    pub flyout_position: String,
    pub show_labels: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            shortcut: "Ctrl+Alt+P".to_string(),
            default_action: "lock".to_string(),
            extra_responsiveness: false,
            launch_at_startup: false,
            confirm_shutdown: true,
            flyout_position: "center".to_string(),
            show_labels: false,
        }
    }
}

pub fn load_settings(app: &AppHandle) -> Result<Settings, String> {
    let config_dir = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?;

    fs::create_dir_all(&config_dir).map_err(|error| error.to_string())?;

    let file_path = config_dir.join("settings.json");

    println!("Settings path: {}", file_path.display());

    match fs::read_to_string(&file_path) {
        Ok(data) => {
            println!("Loading existing settings");

            serde_json::from_str(&data).map_err(|error| error.to_string())
        }

        Err(error) if error.kind() == ErrorKind::NotFound => {
            println!("Creating default settings");

            let settings = Settings::default();

            let json =
                serde_json::to_string_pretty(&settings).map_err(|error| error.to_string())?;

            fs::write(&file_path, json).map_err(|error| error.to_string())?;

            Ok(settings)
        }

        Err(error) => Err(error.to_string()),
    }
}
// Merge just this preference so other settings and unknown JSON fields survive a save.
pub fn save_extra_responsiveness(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    let path = dir.join("settings.json");
    let mut values = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(&bytes)
            .map_err(|e| format!("Could not read settings.json: {e}"))?,
        Err(error) if error.kind() == ErrorKind::NotFound => serde_json::Map::new(),
        Err(error) => return Err(error.to_string()),
    };
    values.insert("extraResponsiveness".into(), enabled.into());
    let json = serde_json::to_vec_pretty(&values).map_err(|e| e.to_string())?;
    let temporary = dir.join("settings.json.tmp");
    fs::write(&temporary, json).map_err(|e| e.to_string())?;
    fs::rename(temporary, path).map_err(|e| e.to_string())
}
