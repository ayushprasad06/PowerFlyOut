mod shortcuts;
mod tray;
mod windows;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let flyout_focused = AtomicBool::new(false);
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            tray::setup_tray(app)?;
            shortcuts::setup_shortcuts(app.handle());
            Ok(())
        })
        .on_window_event(move |window, event| {
            if window.label() == "flyout" {
                // Only dismiss after this flyout has actually gained focus.
                match event {
                    tauri::WindowEvent::Focused(focused) => {
                        let was_focused = flyout_focused.swap(*focused, Ordering::Relaxed);
                        if was_focused && !focused {
                            let _ = window.close();
                        }
                    }
                    tauri::WindowEvent::Destroyed => flyout_focused.store(false, Ordering::Relaxed),
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![windows::open_flyout])
        .build(tauri::generate_context!())
        .expect("Error while building PowerFlyOut")
        .run(|_app, event| {
            if let tauri::RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
