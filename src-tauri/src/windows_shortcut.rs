// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

#[tauri::command]
pub fn open_keyboard_settings() -> Result<(), String> {
    open::that_detached("ms-settings:personalization-textinput-copilot-hardwarekey")
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn windows_shortcut_status() -> Result<&'static str, String> {
    #[cfg(windows)]
    return read_status().map_err(|error| error.to_string());
    #[cfg(not(windows))]
    Ok("unsupported")
}

// https://learn.microsoft.com/windows/apps/develop/windows-integration/microsoft-copilot-key-provider
#[cfg(windows)]
fn read_status() -> std::io::Result<&'static str> {
    use std::io::ErrorKind;
    use windows::ApplicationModel::Package;
    use winreg::{RegKey, enums::*};

    let version = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")?;
    let build: String = version.get_value("CurrentBuildNumber")?;
    if build.parse::<u32>().map_err(std::io::Error::other)? < 22621 {
        return Ok("unsupported");
    }
    let key = match RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\Shell\BrandedKey")
    {
        Ok(key) => key,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok("unconfigured"),
        Err(error) => return Err(error),
    };
    let read = |name: &str| match key.get_value::<String, _>(name) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        result => result,
    };
    // The provider is App, even when the Settings entry point started this process.
    let family = Package::Current()
        .and_then(|package| package.Id())
        .and_then(|id| id.FamilyName());
    if let Ok(family) = family
        && assigned(
            &read("BrandedKeyChoiceType")?,
            &read("AppAumid")?,
            &family.to_string(),
        )
    {
        return Ok("configured");
    }
    Ok("unconfigured")
}

#[cfg(any(windows, test))]
fn assigned(choice: &str, app: &str, family: &str) -> bool {
    matches!(choice, "App" | "AppEnforcedByPolicy")
        && app.eq_ignore_ascii_case(&format!("{family}!App"))
}

#[test]
fn checks_current_target_and_provider_identity() {
    assert!(assigned("App", "package!App", "package"));
    assert!(assigned("AppEnforcedByPolicy", "package!App", "package"));
    assert!(!assigned("Search", "package!App", "package"));
    assert!(!assigned("App", "other!App", "package"));
    assert!(!assigned("App", "package!Settings", "package"));
}
