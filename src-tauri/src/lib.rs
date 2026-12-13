mod shortcuts;
mod tray;
mod windows;
use std::sync::atomic::{AtomicBool, Ordering};

// Only open the menu. Never execute a power action from a URI.
fn route_launch(app: &tauri::AppHandle, args: Vec<String>) {
    if args.iter().any(|arg| {
        arg.trim_end_matches('/')
            .eq_ignore_ascii_case("powerflyout-demo://release")
    }) {
        return;
    }
    // Start menu requests Settings. A plain Copilot launch has no arguments.
    let settings = args.iter().any(|arg| arg == "--settings");
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if !settings {
            if let Err(error) = windows::open_flyout(app).await {
                eprintln!("{error}");
            }
        } else if let Err(error) = windows::open_settings(&app) {
            eprintln!("{error}");
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let flyout_focused = AtomicBool::new(false);
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            route_launch(app, args);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            tray::setup_tray(app)?;
            shortcuts::setup_shortcuts(app.handle());
            route_launch(app.handle(), std::env::args().collect());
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
