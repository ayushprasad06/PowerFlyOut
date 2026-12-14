use crate::actions::{Opening, PowerAction, ShutdownStep, check_suspend_available};
use crate::settings::{MenuPrefs, Settings};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::async_runtime::{Mutex, Receiver, Sender, channel};
use tauri::window::{Color, Effect, EffectsBuilder};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri::{Emitter, PhysicalPosition, PhysicalSize};

// Window operations run off the UI thread, one at a time. Native callbacks never lock this mutex.
struct Flyout {
    settings: Settings,
    revision: u64,
    opening: Opening,
    destroyed: Receiver<()>,
}

pub fn setup_flyout(app: &AppHandle, settings: Settings) {
    let (sender, destroyed) = channel(1);
    let enabled = settings.responsive();
    app.manage(sender);
    app.manage(Mutex::new(Flyout {
        settings,
        revision: 0,
        opening: Opening::Preview,
        destroyed,
    }));
    if enabled {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let state = app.state::<Mutex<Flyout>>();
            let mut flyout = state.lock().await;
            if !flyout.settings.responsive() {
                return;
            }
            if let Err(error) = flyout.prepare(&app, true).await {
                eprintln!("Failed to prepare flyout: {error}");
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
        if self.settings.responsive() {
            window.hide().map_err(|e| e.to_string())
        } else {
            self.destroy(window).await
        }
    }
}

fn create_flyout(app: &AppHandle) -> Result<WebviewWindow, String> {
    let window = WebviewWindowBuilder::new(app, "flyout", WebviewUrl::App("index.html".into()))
        .title("PowerFlyOut")
        // Both windows share a WebView2 profile and must use the same scrollbar style.
        .scroll_bar_style(tauri::webview::ScrollBarStyle::FluentOverlay)
        .transparent(true)
        .effects(
            EffectsBuilder::new()
                .effect(Effect::Acrylic)
                .color(Color(0, 0, 0, 0))
                .build(),
        )
        .center()
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .background_color(Color(0, 0, 0, 0))
        .build()
        .map_err(|e| e.to_string())?;

    #[cfg(windows)]
    {
        use ::windows::Win32::Graphics::Dwm::{
            DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
        };
        let hwnd = window.hwnd().map_err(|e| e.to_string())?;
        // Suppress the Windows 11 compositor outline independently of the webview fill.
        // Older Windows versions can ignore this optional appearance attribute.
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                std::ptr::from_ref(&DWMWCP_ROUND).cast(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                std::ptr::from_ref(&DWMWA_COLOR_NONE).cast(),
                size_of::<u32>() as u32,
            );
        }
    }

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
            if !target.is_visible().unwrap_or(false)
                || (on_blur && target.is_focused().unwrap_or(false))
            {
                return;
            }
            if let Err(error) = flyout.dismiss(&target).await {
                eprintln!("Failed to dismiss flyout: {error}");
            }
        });
    });
    Ok(window)
}

#[derive(Clone, Serialize)]
pub struct MenuSnapshot {
    revision: u64,
    preview: bool,
    confirming: bool,
    prefs: MenuPrefs,
}

fn snapshot(flyout: &Flyout) -> MenuSnapshot {
    MenuSnapshot {
        revision: flyout.revision,
        preview: matches!(flyout.opening, Opening::Preview | Opening::Consumed),
        confirming: flyout.opening == Opening::ConfirmShutdown,
        prefs: flyout.settings.menu.clone(),
    }
}

fn layout(
    app: &AppHandle,
    window: &WebviewWindow,
    prefs: &MenuPrefs,
    opening: Opening,
) -> Result<(), String> {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())
        .ok_or("No display available")?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let vertical = matches!(prefs.position.as_str(), "Left" | "Right");
    let count = prefs.visible.len() as u32;
    let cell = if prefs.labels { 100 } else { 80 };
    let height = if prefs.labels { 92 } else { 80 };
    let (w, h) = if vertical {
        (cell + 24, height * count + 24)
    } else {
        (cell * count + 24, height + 24)
    };
    let pixels = |v: u32| (v as f64 * scale).round() as u32;
    let sized = |v: u32| pixels((v * prefs.size as u32 + 50) / 100);
    // The question must also fit when the regular menu is vertical or has one small button.
    let (w, h) = if opening == Opening::ConfirmShutdown {
        (pixels(280), pixels(116))
    } else {
        (sized(w), sized(h))
    };
    let w = w.min(area.size.width);
    let h = h.min(area.size.height);
    let dx = area.size.width - w;
    let dy = area.size.height - h;
    let pad = pixels(12);
    let x = match prefs.position.as_str() {
        "Left" => pad.min(dx),
        "Right" => dx.saturating_sub(pad),
        _ => dx / 2,
    };
    let y = match prefs.position.as_str() {
        "Top" => pad.min(dy),
        "Bottom" => dy.saturating_sub(pad),
        _ => dy / 2,
    };
    window
        .set_position(PhysicalPosition::new(
            area.position.x + x as i32,
            area.position.y + y as i32,
        ))
        .map_err(|e| e.to_string())?;
    window
        .set_size(PhysicalSize::new(w, h))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_menu_settings(app: AppHandle) -> Result<MenuSnapshot, String> {
    let state = app.state::<Mutex<Flyout>>();
    let flyout = state.lock().await;
    Ok(snapshot(&flyout))
}

#[tauri::command]
pub async fn set_menu_settings(app: AppHandle, prefs: MenuPrefs) -> Result<MenuSnapshot, String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    if prefs == flyout.settings.menu {
        return Ok(snapshot(&flyout));
    }
    flyout.settings.set_menu(prefs)?;
    flyout.revision += 1;
    if flyout.opening == Opening::ConfirmShutdown {
        flyout.opening = Opening::Live;
    }
    let updated = snapshot(&flyout);
    if let Some(window) = app.get_webview_window("flyout") {
        if window.is_visible().map_err(|e| e.to_string())? {
            layout(&app, &window, &updated.prefs, flyout.opening)?;
        }
        window
            .emit_to("flyout", "menu-changed", &updated)
            .map_err(|e| e.to_string())?;
    }
    Ok(updated)
}

fn show_flyout(app: &AppHandle, flyout: &mut Flyout, opening: Opening) -> Result<(), String> {
    let window = match app.get_webview_window("flyout") {
        Some(window) => window,
        None => create_flyout(app)?,
    };
    layout(app, &window, &flyout.settings.menu, opening)?;
    flyout.revision += 1;
    flyout.opening = opening;
    window
        .emit_to("flyout", "menu-changed", snapshot(flyout))
        .map_err(|e| e.to_string())?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn preview_flyout(app: AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    show_flyout(&app, &mut flyout, Opening::Preview)
}

#[tauri::command]
pub async fn activate_action(
    window: WebviewWindow,
    action: PowerAction,
    revision: u64,
    confirmed: Option<bool>,
) -> Result<(), String> {
    if window.label() != "flyout" {
        return Err("Only the power flyout can execute actions.".into());
    }
    let state = window.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    if revision != flyout.revision || !window.is_visible().map_err(|e| e.to_string())? {
        return Err("This flyout is no longer active.".into());
    }
    if !flyout
        .settings
        .menu
        .visible
        .iter()
        .any(|id| id == action.id())
    {
        return Err("This action is hidden.".into());
    }
    let opening = flyout.opening;
    match action {
        PowerAction::Shutdown => {
            let step =
                opening.shutdown_step(flyout.settings.menu.confirm, confirmed.unwrap_or(false))?;
            if matches!(step, ShutdownStep::Ask) {
                return show_flyout(window.app_handle(), &mut flyout, Opening::ConfirmShutdown);
            }
        }
        PowerAction::Restart => opening.require_live()?,
        PowerAction::Sleep | PowerAction::Hibernate => {
            opening.require_live()?;
            check_suspend_available(action)?;
        }
        PowerAction::Lock | PowerAction::SignOut => {
            flyout.opening.activate(|| action.execute())?;
            return flyout.dismiss(&window).await;
        }
    }
    flyout.opening = Opening::Consumed;
    let dismiss = async {
        flyout.dismiss(&window).await?;
        // In reuse mode the hide request is queued on the UI thread.
        if flyout.settings.responsive() && window.is_visible().map_err(|e| e.to_string())? {
            return Err("Could not dismiss the power menu.".into());
        }
        Ok(())
    };
    match execute_after_dismiss(dismiss, move || action.execute()).await {
        Ok(()) => Ok(()),
        Err(ActionError::Dismiss(error)) => {
            flyout.opening = opening;
            Err(error)
        }
        Err(ActionError::Execute(error)) => {
            // The originating webview may have been destroyed during dismissal.
            #[cfg(windows)]
            show_action_error(error.clone());
            Err(error)
        }
    }
}

#[cfg(windows)]
fn show_action_error(error: String) {
    use ::windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use ::windows::core::{HSTRING, w};
    tauri::async_runtime::spawn_blocking(move || unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(error),
            w!("PowerFlyOut"),
            MB_OK | MB_ICONERROR,
        );
    });
}

enum ActionError {
    Dismiss(String),
    Execute(String),
}

async fn execute_after_dismiss(
    dismiss: impl Future<Output = Result<(), String>>,
    execute: impl FnOnce() -> Result<(), String> + Send + 'static,
) -> Result<(), ActionError> {
    dismiss.await.map_err(ActionError::Dismiss)?;
    tauri::async_runtime::spawn_blocking(execute)
        .await
        .map_err(|e| ActionError::Execute(e.to_string()))?
        .map_err(ActionError::Execute)
}

pub async fn open_flyout(app: AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    show_flyout(&app, &mut flyout, Opening::Live)
}

pub async fn toggle_flyout(app: AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    match app.get_webview_window("flyout") {
        Some(window) if window.is_visible().map_err(|e| e.to_string())? => {
            flyout.dismiss(&window).await
        }
        _ => show_flyout(&app, &mut flyout, Opening::Live),
    }
}

#[tauri::command]
pub async fn get_extra_responsiveness(app: AppHandle) -> Result<bool, String> {
    Ok(app
        .state::<Mutex<Flyout>>()
        .lock()
        .await
        .settings
        .responsive())
}

#[tauri::command]
pub async fn set_extra_responsiveness(app: AppHandle, enabled: bool) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    let previous = flyout.settings.responsive();
    if previous == enabled {
        return Ok(());
    }
    flyout.prepare(&app, enabled).await?;
    if let Err(error) = flyout.settings.set_responsive(enabled) {
        flyout.prepare(&app, previous).await?;
        return Err(error);
    }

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn action_waits_for_dismissal_and_surfaces_failure() {
        let dismissed = Arc::new(AtomicBool::new(false));
        let observed = dismissed.clone();
        let result = tauri::async_runtime::block_on(execute_after_dismiss(
            async {
                dismissed.store(true, Ordering::SeqCst);
                Ok(())
            },
            move || {
                assert!(observed.load(Ordering::SeqCst));
                Err("mock suspend failure".into())
            },
        ));
        assert!(matches!(result, Err(ActionError::Execute(e)) if e == "mock suspend failure"));
    }

    #[test]
    fn failed_dismissal_skips_suspend() {
        let result = tauri::async_runtime::block_on(execute_after_dismiss(
            async { Err("mock dismissal failure".into()) },
            || panic!("suspend ran after dismissal failed"),
        ));
        assert!(matches!(result, Err(ActionError::Dismiss(e)) if e == "mock dismissal failure"));
    }
}
