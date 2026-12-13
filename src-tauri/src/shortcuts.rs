use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::windows;

pub fn setup_shortcuts(app: &AppHandle) {
    let result = app
        .global_shortcut()
        .on_shortcut("Ctrl+Alt+P", |app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                let app = app.clone();

                tauri::async_runtime::spawn(async move {
                    if let Err(error) = windows::toggle_flyout(app).await {
                        eprintln!("{error}");
                    }
                });
            }
        });

    if let Err(error) = result {
        eprintln!("Failed to register shortcut: {error}");
    }
}
