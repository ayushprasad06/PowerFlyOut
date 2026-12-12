mod windows;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            tray::setup_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "flyout" {
                if let tauri::WindowEvent::Focused(false) = event {
                    let _ = window.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            windows::open_flyout
        ])
        .build(tauri::generate_context!())
        .expect("Error while building PowerFlyOut")
        .run(|_app, event| {
            if let tauri::RunEvent::ExitRequested {
                api,
                code: None,
                ..
            } = event
            {
                api.prevent_exit();
            }
        });
}