// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use crate::{settings::Settings, windows};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

static RECORDING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn record_shortcut(recording: bool) {
    RECORDING.store(recording, Ordering::Relaxed);
}

fn parse(keys: &str) -> Result<Shortcut, String> {
    let shortcut = keys
        .replace("Win+", "Super+")
        .parse::<Shortcut>()
        .map_err(|_| "Choose a supported key combination.")?;
    if shortcut.mods.is_empty() {
        return Err("Include Ctrl, Alt, Shift or Win.".into());
    }
    Ok(shortcut)
}

mod altgr;

fn activate(app: &AppHandle) {
    // Windows consumes the registered combination before the webview sees it.
    if RECORDING.load(Ordering::Relaxed) {
        let _ = app.emit_to("main", "record-active-shortcut", ());
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = windows::toggle_flyout(app).await {
            eprintln!("{error}");
        }
    });
}

fn register(app: &AppHandle, keys: &str, shortcut: Shortcut) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            activate(app);
        })
        .map_err(|_| {
            format!(
                "Windows couldn't register {keys}. It may be reserved or in use by another app."
            )
        })
}

pub fn setup_shortcuts(app: &AppHandle, settings: &Settings) {
    let (keys, enabled) = settings.shortcut();
    if enabled {
        if let Err(error) = parse(keys).and_then(|shortcut| {
            register(app, keys, shortcut)?;
            altgr::update(app, Some(shortcut))
        }) {
            eprintln!("{error}");
        }
    }
}

pub fn active(app: &AppHandle, keys: &str) -> Option<Shortcut> {
    parse(keys)
        .ok()
        .filter(|key| app.global_shortcut().is_registered(*key))
}

pub fn change(
    app: &AppHandle,
    settings: &mut Settings,
    keys: &str,
    enabled: bool,
) -> Result<(), String> {
    let candidate = parse(keys)?;
    let previous = active(app, settings.shortcut().0);
    let next = enabled.then_some(candidate);
    if previous == next {
        return settings.set_shortcut(keys, enabled);
    }

    // Reserve the new combination first so a conflict leaves the current one intact.
    if let Some(key) = next {
        register(app, keys, key)?;
    }
    let manager = app.global_shortcut();
    let result = (|| {
        if let Some(key) = previous {
            manager
                .unregister(key)
                .map_err(|_| "Could not release the previous shortcut.")?;
        }
        altgr::update(app, next)?;
        settings.set_shortcut(keys, enabled)
    })();
    if result.is_err() {
        altgr::update(app, previous)?;
        if let Some(key) = next {
            manager.unregister(key).map_err(|e| e.to_string())?;
        }
        if let Some(key) = previous {
            if !manager.is_registered(key) {
                register(app, settings.shortcut().0, key)?;
            }
        }
    }
    result
}
