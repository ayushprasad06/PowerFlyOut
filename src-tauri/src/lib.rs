use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
async fn open_flyout(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("flyout") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    WebviewWindowBuilder::new(&app, "flyout", WebviewUrl::App("index.html".into()))
        .title("PowerFlyOut")
        .inner_size(450.0, 120.0)
        .center()
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            if window.label() == "flyout" {
                if let tauri::WindowEvent::Focused(false) = event {
                    let _ = window.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![open_flyout])
        .run(tauri::generate_context!())
        .expect("Error while running PowerFlyOut");
}
