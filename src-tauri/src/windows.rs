use crate::settings;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::async_runtime::{Mutex, Receiver, Sender, channel};
use tauri::window::Color;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

// Window operations run off the UI thread, one at a time. Native callbacks never lock this mutex.
struct Flyout {
    enabled: bool,
    destroyed: Receiver<()>,
}

pub fn setup_flyout(app: &AppHandle, enabled: bool) {
    let (sender, destroyed) = channel(1);
    app.manage(sender);
    app.manage(Mutex::new(Flyout { enabled, destroyed }));
    if enabled {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let state = app.state::<Mutex<Flyout>>();
            let mut flyout = state.lock().await;
            if flyout.enabled {
                if let Err(error) = flyout.prepare(&app, true).await {
                    eprintln!("Failed to prepare flyout: {error}");
                }
            }
        });
    }
}

// Tauri removes the old window label before delivering this RunEvent.
pub fn flyout_destroyed(app: &AppHandle) {
    let _ = app.state::<Sender<()>>().try_send(());
}

impl Flyout {
    async fn destroy(&mut self, window: &WebviewWindow) -> Result<(), String> {
        window.destroy().map_err(|e| e.to_string())?;
        self.destroyed
            .recv()
            .await
            .ok_or("Window event channel closed")?;
        Ok(())
    }

    async fn prepare(&mut self, app: &AppHandle, enabled: bool) -> Result<(), String> {
        match app.get_webview_window("flyout") {
            None if enabled => {
                create_flyout(app)?;
            }
            Some(window) if !enabled && !window.is_visible().map_err(|e| e.to_string())? => {
                self.destroy(&window).await?;
            }
            _ => {}
        }
        Ok(())
    }

    async fn dismiss(&mut self, window: &WebviewWindow) -> Result<(), String> {
        if self.enabled {
            window.hide().map_err(|e| e.to_string())
        } else {
            self.destroy(window).await
        }
    }
}

fn create_flyout(app: &AppHandle) -> Result<WebviewWindow, String> {
    let window = WebviewWindowBuilder::new(app, "flyout", WebviewUrl::App("index.html".into()))
        .title("PowerFlyOut")
        .inner_size(450.0, 120.0)
        .center()
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .background_color(Color(24, 24, 27, 255))
        .build()
        .map_err(|e| e.to_string())?;

    let focused = AtomicBool::new(false);
    let target = window.clone();
    window.on_window_event(move |event| {
        let on_blur = match event {
            WindowEvent::Focused(value) => {
                let had_focus = focused.swap(*value, Ordering::Relaxed);
                if *value || !had_focus {
                    return;
                }
                true
            }
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                false
            }
            _ => return,
        };
        let target = target.clone();
        tauri::async_runtime::spawn(async move {
            let state = target.state::<Mutex<Flyout>>();
            let mut flyout = state.lock().await;
            // Ignore late events for a hidden/destroyed window or one that regained focus.
            if target.is_visible().unwrap_or(false)
                && !(on_blur && target.is_focused().unwrap_or(false))
            {
                if let Err(error) = flyout.dismiss(&target).await {
                    eprintln!("Failed to dismiss flyout: {error}");
                }
            }
        });
    });
    Ok(window)
}

fn show_flyout(app: &AppHandle) -> Result<(), String> {
    let window = match app.get_webview_window("flyout") {
        Some(window) => window,
        None => create_flyout(app)?,
    };
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_flyout(app: AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let _guard = state.lock().await;
    show_flyout(&app)
}

pub async fn toggle_flyout(app: AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    if let Some(window) = app.get_webview_window("flyout") {
        if window.is_visible().map_err(|e| e.to_string())? {
            return flyout.dismiss(&window).await;
        }
    }
    show_flyout(&app)
}

#[tauri::command]
pub async fn get_extra_responsiveness(app: AppHandle) -> Result<bool, String> {
    Ok(app.state::<Mutex<Flyout>>().lock().await.enabled)
}

#[tauri::command]
pub async fn set_extra_responsiveness(app: AppHandle, enabled: bool) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    let previous = flyout.enabled;
    if previous == enabled {
        return Ok(());
    }
    flyout.prepare(&app, enabled).await?;
    if let Err(error) = settings::save_extra_responsiveness(&app, enabled) {
        flyout.prepare(&app, previous).await?;
        return Err(error);
    }
    flyout.enabled = enabled;
    Ok(())
}

pub fn open_settings(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.unminimize().map_err(|e| e.to_string())?;
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .ok_or("Settings window configuration missing")?;

    WebviewWindowBuilder::from_config(app, config)
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}
