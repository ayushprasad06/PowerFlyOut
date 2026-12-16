// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::{fs, io::ErrorKind, path::PathBuf};
use tauri::{AppHandle, Manager};

const ACTIONS: [&str; 6] = [
    "shutdown",
    "restart",
    "sleep",
    "hibernate",
    "lock",
    "signout",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MenuPrefs {
    #[serde(default)]
    pub confirm: bool,
    #[serde(default, rename = "confirmRestart")]
    pub confirm_restart: bool,
    pub theme: String,
    pub transparency: u8,
    #[serde(rename = "acrylicEnabled")]
    pub acrylic_enabled: bool,
    #[serde(default = "medium_size")]
    pub size: u8,
    pub labels: bool,
    #[serde(default = "default_accent_indicator", rename = "accentIndicator")]
    pub accent_indicator: bool,
    pub animations: bool,
    pub position: String,
    pub order: Vec<String>,
    pub visible: Vec<String>,
    pub highlighted: String,
}

fn is_windows_10(version: windows_version::OsVersion, server: bool) -> bool {
    !server && version.major == 10 && version.minor == 0 && (10240..22000).contains(&version.build)
}

pub fn default_acrylic_enabled() -> bool {
    static ENABLED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        !is_windows_10(
            windows_version::OsVersion::current(),
            windows_version::is_server(),
        )
    });
    *ENABLED
}

fn default_accent_indicator() -> bool {
    true
}

fn medium_size() -> u8 {
    100
}

fn action_list(value: Option<&Value>, fallback: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    if let Some(items) = value.and_then(Value::as_array) {
        for id in items.iter().filter_map(Value::as_str) {
            if ACTIONS.contains(&id) && !result.iter().any(|s| s == id) {
                result.push(id.to_owned());
            }
        }
    }
    if result.is_empty() {
        result.extend(fallback.iter().map(|id| id.to_string()));
    }
    result
}

impl MenuPrefs {
    pub fn read(fields: &Map<String, Value>) -> Self {
        let choice = |key: &str, options: &[&str], default: &str| {
            let value = fields.get(key).and_then(Value::as_str).unwrap_or(default);
            options
                .iter()
                .find(|s| s.eq_ignore_ascii_case(value))
                .copied()
                .unwrap_or(default)
                .to_owned()
        };
        let mut order = action_list(fields.get("actionOrder"), &ACTIONS);
        for id in ACTIONS {
            if !order.iter().any(|s| s == id) {
                order.push(id.into());
            }
        }
        let visible = action_list(fields.get("visibleActions"), &ACTIONS[..5]);
        let mut highlighted = choice("defaultAction", &ACTIONS, "sleep");
        if !visible.contains(&highlighted) {
            highlighted = order
                .iter()
                .find(|id| visible.contains(id))
                .unwrap()
                .clone();
        }
        let acrylic_enabled = fields
            .get("acrylicEnabled")
            .and_then(Value::as_bool)
            .unwrap_or_else(default_acrylic_enabled);
        // Prefer the selected mode's value when upgrading a two-slider profile.
        let legacy_standard = fields.get("standardTransparency").and_then(Value::as_i64);
        let shared = fields.get("transparency").and_then(Value::as_i64);
        let transparency = if acrylic_enabled {
            shared.or(legacy_standard)
        } else {
            legacy_standard.or(shared)
        };
        Self {
            confirm: fields
                .get("confirmShutdown")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            confirm_restart: fields
                .get("confirmRestart")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            size: fields
                .get("powerMenuSize")
                .and_then(Value::as_u64)
                .filter(|v| [70, 85, 100, 120, 140].contains(v))
                .unwrap_or(100) as u8,
            theme: choice("theme", &["System", "Light", "Dark"], "System"),
            position: choice(
                "flyoutPosition",
                &["Top", "Center", "Bottom", "Left", "Right"],
                "Center",
            ),
            transparency: transparency.unwrap_or(50).clamp(0, 100) as u8,
            acrylic_enabled,
            labels: fields
                .get("showLabels")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            accent_indicator: fields
                .get("accentIndicator")
                .and_then(Value::as_bool)
                .unwrap_or_else(default_accent_indicator),
            animations: fields
                .get("animations")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            order,
            visible,
            highlighted,
        }
    }

    fn write(&self, fields: &mut Map<String, Value>) {
        fields.remove("standardTransparency");
        for (key, value) in [
            ("confirmShutdown", json!(self.confirm)),
            ("confirmRestart", json!(self.confirm_restart)),
            ("theme", json!(self.theme.to_lowercase())),
            ("flyoutPosition", json!(self.position.to_lowercase())),
            ("actionOrder", json!(self.order)),
            ("visibleActions", json!(self.visible)),
            ("defaultAction", json!(self.highlighted)),
            ("showLabels", json!(self.labels)),
            ("transparency", json!(self.transparency)),
            ("acrylicEnabled", json!(self.acrylic_enabled)),
            ("powerMenuSize", json!(self.size)),
            ("accentIndicator", json!(self.accent_indicator)),
            ("animations", json!(self.animations)),
        ] {
            fields.insert(key.into(), value);
        }
    }
}

pub struct Settings {
    path: PathBuf,
    fields: Map<String, Value>,
    pub menu: MenuPrefs,
}

impl Settings {
    pub fn load(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        Self::load_dir(
            app.path().app_config_dir()?,
            crate::startup::enable_first_run_default,
        )
    }

    fn load_dir(
        dir: PathBuf,
        enable_startup: impl FnOnce() -> std::io::Result<()>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        fs::create_dir_all(&dir)?;
        let path = dir.join("settings.json");
        let fields = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Map<String, Value>>(&bytes) {
                Ok(fields) => fields,
                Err(_) => {
                    // Retain the malformed document before restoring defaults.
                    let stamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)?
                        .as_nanos();
                    fs::rename(&path, dir.join(format!("settings.invalid-{stamp}.json")))?;
                    Map::new()
                }
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {
                // Only a new profile gets the default. Later launches honor Windows' state.
                if let Err(error) = enable_startup() {
                    eprintln!("Could not enable launch at startup: {error}");
                }
                Map::new()
            }
            Err(e) => return Err(e.into()),
        };
        let menu = MenuPrefs::read(&fields);
        let mut store = Self { path, fields, menu };
        if !store.path.exists() {
            let mut fields = store.fields.clone();
            store.menu.write(&mut fields);
            fields.insert("extraResponsiveness".into(), json!(false));
            fields.insert("shortcut".into(), json!("Alt+Q"));
            fields.insert("shortcutEnabled".into(), json!(true));
            store.commit(fields)?;
        }
        Ok(store)
    }

    pub fn shortcut(&self) -> (&str, bool) {
        let enabled = self.fields.get("shortcutEnabled").and_then(Value::as_bool);
        let keys = self.fields.get("shortcut").and_then(Value::as_str);
        // Older builds wrote this placeholder without a corresponding toggle.
        let keys = match (keys, enabled) {
            (None, _) | (Some("Ctrl+Alt+P"), None) => "Alt+Q",
            (Some(keys), _) => keys,
        };
        (keys, enabled.unwrap_or(true))
    }

    pub fn set_shortcut(&mut self, keys: &str, enabled: bool) -> Result<(), String> {
        let mut fields = self.fields.clone();
        fields.insert("shortcut".into(), json!(keys));
        fields.insert("shortcutEnabled".into(), json!(enabled));
        self.commit(fields)
    }

    pub fn responsive(&self) -> bool {
        self.fields
            .get("extraResponsiveness")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    fn commit(&mut self, fields: Map<String, Value>) -> Result<(), String> {
        let tmp = self.path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(&fields).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes)
            .and_then(|_| fs::rename(tmp, &self.path))
            .map_err(|e| e.to_string())?;
        self.fields = fields;
        Ok(())
    }

    pub fn set_menu(&mut self, menu: MenuPrefs) -> Result<(), String> {
        if !menu.visible.iter().any(|id| ACTIONS.contains(&id.as_str())) {
            return Err("Keep at least one power action visible.".into());
        }
        let mut fields = self.fields.clone();
        menu.write(&mut fields);
        let normalized = MenuPrefs::read(&fields);
        normalized.write(&mut fields);
        self.commit(fields)?;
        self.menu = normalized;
        Ok(())
    }

    pub fn set_responsive(&mut self, enabled: bool) -> Result<(), String> {
        let mut fields = self.fields.clone();
        fields.insert("extraResponsiveness".into(), json!(enabled));
        self.commit(fields)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_new_profile_enables_startup() {
        let dir = std::env::temp_dir().join(format!(
            "PowerFlyOut-first-run-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut calls = 0;
        for _ in 0..2 {
            Settings::load_dir(dir.clone(), || {
                calls += 1;
                Ok(())
            })
            .unwrap();
        }
        assert_eq!(calls, 1);
        fs::remove_file(dir.join("settings.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn confirmation_defaults_off_and_reads_and_writes_the_existing_key() {
        let mut fields = Map::new();
        let mut prefs = MenuPrefs::read(&fields);
        assert!(!prefs.confirm);
        assert!(!prefs.confirm_restart);
        prefs.confirm_restart = true;
        prefs.write(&mut fields);
        assert_eq!(fields["confirmShutdown"], false);
        assert!(MenuPrefs::read(&fields).confirm_restart);
        prefs.confirm_restart = false;
        prefs.confirm = true;
        prefs.write(&mut fields);
        assert!(MenuPrefs::read(&fields).confirm);
        assert!(!MenuPrefs::read(&fields).confirm_restart);
        fields.insert("confirmShutdown".into(), json!("invalid"));
        assert!(!MenuPrefs::read(&fields).confirm);
    }

    #[test]
    fn only_windows_10_desktops_default_to_standard() {
        use windows_version::OsVersion;
        let version = |build| OsVersion::new(10, 0, 0, build);
        assert!(is_windows_10(version(10240), false));
        assert!(is_windows_10(version(19045), false));
        assert!(!is_windows_10(version(22000), false));
        assert!(!is_windows_10(version(26100), false));
        assert!(!is_windows_10(version(20348), true));
        assert!(!is_windows_10(version(0), false));
        for enabled in [true, false] {
            let mut fields = Map::new();
            fields.insert("acrylicEnabled".into(), json!(enabled));
            assert_eq!(MenuPrefs::read(&fields).acrylic_enabled, enabled);
        }
    }

    #[test]
    fn transparency_migrates_selected_mode_and_survives_toggles() {
        let mut fields = Map::new();
        let defaults = MenuPrefs::read(&fields);
        assert_eq!(defaults.acrylic_enabled, default_acrylic_enabled());
        fields.insert("acrylicEnabled".into(), json!(true));
        assert_eq!(defaults.transparency, 50);
        fields.insert("transparency".into(), json!(78));
        fields.insert("standardTransparency".into(), json!(42));
        assert_eq!(MenuPrefs::read(&fields).transparency, 78);
        fields.insert("acrylicEnabled".into(), json!(false));
        let mut prefs = MenuPrefs::read(&fields);
        assert_eq!(prefs.transparency, 42);
        for enabled in [true, false] {
            prefs.acrylic_enabled = enabled;
            prefs.write(&mut fields);
            assert!(!fields.contains_key("standardTransparency"));
            assert_eq!(MenuPrefs::read(&fields), prefs);
        }
        fields.insert("transparency".into(), json!(-1));
        assert_eq!(MenuPrefs::read(&fields).transparency, 0);
        fields.insert("transparency".into(), json!(110));
        assert_eq!(MenuPrefs::read(&fields).transparency, 100);
    }

    #[test]
    fn accent_indicator_defaults_on_and_preserves_off() {
        let mut fields = Map::new();
        let mut prefs = MenuPrefs::read(&fields);
        assert!(prefs.accent_indicator);
        prefs.accent_indicator = false;
        prefs.write(&mut fields);
        assert_eq!(fields["accentIndicator"], false);
        assert!(!MenuPrefs::read(&fields).accent_indicator);
    }

    #[test]
    fn legacy_fields_keep_valid_selection_and_settings() {
        let mut fields = json!({"defaultAction":"lock","theme":"dark","customField":17})
            .as_object()
            .unwrap()
            .clone();
        let prefs = MenuPrefs::read(&fields);
        assert_eq!(prefs.visible, ACTIONS[..5]);
        assert_eq!(prefs.highlighted, "lock");
        assert_eq!(prefs.theme, "Dark");
        prefs.write(&mut fields);
        assert_eq!(fields["customField"], 17);
        assert_eq!(MenuPrefs::read(&fields), prefs);
    }

    #[test]
    fn damaged_lists_are_repaired_in_user_order() {
        let fields = json!({"actionOrder":["lock","restart","lock","unknown"],
            "visibleActions":["restart","lock"],"defaultAction":"sleep","transparency":130});
        let prefs = MenuPrefs::read(fields.as_object().unwrap());
        assert_eq!(
            prefs.order,
            [
                "lock",
                "restart",
                "shutdown",
                "sleep",
                "hibernate",
                "signout"
            ]
        );
        assert_eq!(prefs.highlighted, "lock");
        assert_eq!(prefs.transparency, 100);
        let empty = json!({"visibleActions":[null,"missing"]});
        assert_eq!(
            MenuPrefs::read(empty.as_object().unwrap()).visible,
            ACTIONS[..5]
        );
    }
}
