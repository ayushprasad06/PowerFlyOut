// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use crate::actions::{ConfirmationStep, Opening, PowerAction, check_suspend_available};
use crate::appearance::{AcrylicStatus, SystemAppearance};
use crate::settings::{MenuPrefs, Settings};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::async_runtime::{Mutex, Receiver, Sender, channel};
use tauri::window::Color;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri::{Emitter, PhysicalPosition, PhysicalSize};

const EXIT_MS: u64 = 135;

// Window operations run off the UI thread, one at a time. Native callbacks never lock this mutex.
struct Flyout {
    settings: Settings,
    system: SystemAppearance,
    acrylic_status: AcrylicStatus,
    acrylic_applied: bool,
    native_corners: bool,
    revision: u64,
    opening: Opening,
    closing_revision: Option<u64>,
    first_frame: FirstFrame,
    destroyed: Receiver<()>,
}

#[derive(Clone, Copy, PartialEq)]
enum FirstFrame {
    Preloading,
    ShowWhenReady,
    Ready,
}

pub fn setup_flyout(app: &AppHandle, settings: Settings) {
    let (sender, destroyed) = channel(1);
    let enabled = settings.responsive();
    let (system, mut changes) = SystemAppearance::watch();
    app.manage(sender);
    app.manage(Mutex::new(Flyout {
        settings,
        acrylic_status: system.status(),
        system,
        acrylic_applied: false,
        native_corners: false,
        revision: 0,
        opening: Opening::Preview,
        closing_revision: None,
        first_frame: FirstFrame::Preloading,
        destroyed,
    }));
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        while changes.recv().await.is_some() {
            let state = handle.state::<Mutex<Flyout>>();
            let mut flyout = state.lock().await;
            flyout.refresh_material(&handle);
        }
    });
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
    // System changes only affect the surface. Preserve the active action,
    // confirmation state, revision and any pending dismissal.
    fn refresh_material(&mut self, app: &AppHandle) {
        let previous = (self.acrylic_status, self.native_corners);
        let window = app.get_webview_window("flyout");
        self.sync_material(app, window.as_ref());
        if previous != (self.acrylic_status, self.native_corners)
            && let Some(window) = window
        {
            let _ = window.emit_to("flyout", "menu-changed", snapshot(self));
        }
    }

    fn sync_material(&mut self, app: &AppHandle, window: Option<&WebviewWindow>) {
        let mut status = self.system.status();
        let enabled = self.settings.menu.acrylic_enabled && status == AcrylicStatus::Available;
        if let Some(window) = window {
            if enabled && !self.acrylic_applied {
                // Tauri's set_effects discards native errors. Use its existing
                // vibrancy library directly so a failed request can fall back.
                match window_vibrancy::apply_acrylic(window, Some((0, 0, 0, 0))) {
                    Ok(()) => {
                        self.acrylic_applied = true;
                        self.native_corners = configure_corners(window, true);
                    }
                    Err(error) => {
                        eprintln!("Cannot apply Acrylic: {error}");
                        status = AcrylicStatus::Unavailable;
                    }
                }
            } else if !enabled && self.acrylic_applied {
                match window_vibrancy::clear_acrylic(window) {
                    Ok(()) => {
                        self.acrylic_applied = false;
                        self.native_corners = configure_corners(window, false);
                    }
                    Err(error) => eprintln!("Cannot clear Acrylic: {error}"),
                }
            }
        }
        if status != self.acrylic_status {
            self.acrylic_status = status;
            let _ = app.emit_to("main", "acrylic-changed", status);
        }
    }

    fn create_window(&mut self, app: &AppHandle) -> Result<WebviewWindow, String> {
        let window = create_flyout(app)?;
        self.first_frame = FirstFrame::Preloading;
        self.acrylic_applied = false;
        self.native_corners = configure_corners(&window, false);
        self.sync_material(app, Some(&window));
        Ok(window)
    }

    fn is_opening_or_visible(&self, window: &WebviewWindow) -> Result<bool, String> {
        if self.first_frame == FirstFrame::ShowWhenReady {
            return Ok(true);
        }
        window.is_visible().map_err(|e| e.to_string())
    }

    async fn destroy(&mut self, window: &WebviewWindow) -> Result<(), String> {
        window.destroy().map_err(|e| e.to_string())?;
        self.destroyed
            .recv()
            .await
            .ok_or("Window event channel closed")?;
        self.revision += 1;
        self.first_frame = FirstFrame::Preloading;
        Ok(())
    }

    async fn prepare(&mut self, app: &AppHandle, enabled: bool) -> Result<(), String> {
        match app.get_webview_window("flyout") {
            None if enabled => {
                self.create_window(app)?;
            }
            Some(window) if !enabled && !self.is_opening_or_visible(&window)? => {
                self.destroy(&window).await?;
            }
            _ => {}
        }
        Ok(())
    }

    async fn request_dismiss(&mut self, window: &WebviewWindow) -> Result<(), String> {
        if self.closing_revision.is_some() {
            return Ok(());
        }
        if self.first_frame != FirstFrame::Ready
            || !self.settings.menu.animations
            || !system_animations_enabled()
        {
            return self.dismiss(window).await;
        }
        let revision = self.revision;
        self.closing_revision = Some(revision);
        if window
            .emit_to("flyout", "menu-changed", snapshot(self))
            .is_err()
        {
            return self.dismiss(window).await;
        }
        // Release the lifecycle lock during the exit so a new trigger can reopen immediately.
        let window = window.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(EXIT_MS)).await;
            let state = window.state::<Mutex<Flyout>>();
            let mut flyout = state.lock().await;
            if flyout.closing_revision == Some(revision)
                && let Err(error) = flyout.dismiss(&window).await
            {
                eprintln!("Failed to dismiss flyout: {error}");
            }
        });
        Ok(())
    }

    async fn dismiss(&mut self, window: &WebviewWindow) -> Result<(), String> {
        self.closing_revision = None;
        if self.settings.responsive() {
            if self.first_frame == FirstFrame::ShowWhenReady {
                self.first_frame = FirstFrame::Preloading;
            }
            window.hide().map_err(|e| e.to_string())
        } else {
            self.destroy(window).await
        }
    }
}

#[cfg(windows)]
fn system_animations_enabled() -> bool {
    use ::windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    use ::windows::core::BOOL;
    let mut enabled = BOOL::default();
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(std::ptr::from_mut(&mut enabled).cast()),
            Default::default(),
        )
        .is_ok()
            && enabled.as_bool()
    }
}

#[cfg(not(windows))]
fn system_animations_enabled() -> bool {
    false
}

// Native rounding adds a frame to an otherwise transparent window. Only
// acrylic needs DWM to clip the backdrop behind the webview.
fn configure_corners(window: &WebviewWindow, acrylic: bool) -> bool {
    use ::windows::Win32::Graphics::Dwm::{
        DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    let preference = if acrylic {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    unsafe {
        // Windows 10 lacks these attributes. Keep CSS rounding there.
        let applied = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            std::ptr::from_ref(&preference).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            std::ptr::from_ref(&DWMWA_COLOR_NONE).cast(),
            size_of::<u32>() as u32,
        );
        acrylic && applied.is_ok()
    }
}

fn create_flyout(app: &AppHandle) -> Result<WebviewWindow, String> {
    let window = WebviewWindowBuilder::new(app, "flyout", WebviewUrl::App("index.html".into()))
        .title("PowerFlyOut")
        // Both windows share a WebView2 profile and must use the same scrollbar style.
        .scroll_bar_style(tauri::webview::ScrollBarStyle::FluentOverlay)
        .transparent(true)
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
            DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute,
        };
        use ::windows::core::BOOL;
        let hwnd = window.hwnd().map_err(|e| e.to_string())?;
        unsafe {
            // Skip native window transitions so the glass can appear immediately on show.
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TRANSITIONS_FORCEDISABLED,
                std::ptr::from_ref(&BOOL(1)).cast(),
                size_of::<BOOL>() as u32,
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
            if let Err(error) = flyout.request_dismiss(&target).await {
                eprintln!("Failed to dismiss flyout: {error}");
            }
        });
    });
    Ok(window)
}

#[derive(Clone, Serialize)]
pub struct MenuSnapshot {
    #[serde(rename = "nativeCorners")]
    native_corners: bool,
    #[serde(rename = "acrylicStatus")]
    acrylic_status: AcrylicStatus,
    revision: u64,
    #[serde(rename = "exitMs")]
    exit_ms: u64,
    #[serde(rename = "needsFirstFrame")]
    needs_first_frame: bool,
    preview: bool,
    confirming: Option<&'static str>,
    prefs: MenuPrefs,
}

fn snapshot(flyout: &Flyout) -> MenuSnapshot {
    MenuSnapshot {
        native_corners: flyout.native_corners,
        acrylic_status: flyout.acrylic_status,
        revision: flyout.revision,
        exit_ms: if flyout.closing_revision.is_some() {
            EXIT_MS
        } else {
            0
        },
        needs_first_frame: flyout.first_frame != FirstFrame::Ready,
        preview: matches!(flyout.opening, Opening::Preview | Opening::Consumed),
        confirming: match flyout.opening {
            Opening::Confirm(action) => Some(action.id()),
            _ => None,
        },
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
    let (w, h) = if matches!(opening, Opening::Confirm(_)) {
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
    let mut flyout = state.lock().await;
    flyout.refresh_material(&app);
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
    if matches!(flyout.opening, Opening::Confirm(_)) {
        flyout.opening = Opening::Live;
    }
    let window = app.get_webview_window("flyout");
    flyout.sync_material(&app, window.as_ref());
    let updated = snapshot(&flyout);
    if let Some(window) = window {
        if flyout.is_opening_or_visible(&window)? {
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
        Some(window) => {
            flyout.sync_material(app, Some(&window));
            window
        }
        None => flyout.create_window(app)?,
    };
    layout(app, &window, &flyout.settings.menu, opening)?;
    flyout.revision += 1;
    flyout.opening = opening;
    flyout.closing_revision = None;
    window
        .emit_to("flyout", "menu-changed", snapshot(flyout))
        .map_err(|e| e.to_string())?;
    if flyout.first_frame == FirstFrame::Ready {
        reveal(&window)?;
    } else {
        flyout.first_frame = FirstFrame::ShowWhenReady;
    }
    Ok(())
}

fn reveal(window: &WebviewWindow) -> Result<(), String> {
    #[cfg(windows)]
    if let Some(settings) = window.app_handle().get_webview_window("main") {
        let flyout = window.clone();
        // Show and activate in one UI-thread turn so Settings cannot sit above the menu.
        return window
            .run_on_main_thread(move || {
                use ::windows::Win32::UI::WindowsAndMessaging::{
                    BringWindowToTop, GetForegroundWindow,
                };
                let from_settings = settings
                    .hwnd()
                    .is_ok_and(|hwnd| hwnd == unsafe { GetForegroundWindow() });
                if let Err(error) = flyout.show() {
                    eprintln!("Failed to show flyout: {error}");
                    return;
                }
                if from_settings && let Ok(hwnd) = flyout.hwnd() {
                    // Both windows belong to this thread. Leave other applications alone.
                    let _ = unsafe { BringWindowToTop(hwnd) };
                }
                if let Err(error) = flyout.set_focus() {
                    eprintln!("Failed to focus flyout: {error}");
                }
            })
            .map_err(|e| e.to_string());
    }
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn flyout_ready(window: WebviewWindow, revision: u64) -> Result<(), String> {
    if window.label() != "flyout" {
        return Err("Only the flyout can signal readiness.".into());
    }
    let state = window.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    if revision == flyout.revision {
        let pending_open = flyout.first_frame == FirstFrame::ShowWhenReady;
        flyout.first_frame = FirstFrame::Ready;
        if pending_open {
            reveal(&window)?;
        }
    }
    Ok(())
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
    if revision != flyout.revision
        || flyout.closing_revision.is_some()
        || !window.is_visible().map_err(|e| e.to_string())?
    {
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
        PowerAction::Shutdown | PowerAction::Restart => {
            let menu = &flyout.settings.menu;
            let enabled = if action == PowerAction::Restart {
                menu.confirm_restart
            } else {
                menu.confirm
            };
            let step = opening.confirmation_step(action, enabled, confirmed.unwrap_or(false))?;
            if matches!(step, ConfirmationStep::Ask) {
                return show_flyout(window.app_handle(), &mut flyout, Opening::Confirm(action));
            }
        }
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
        Some(window)
            if flyout.closing_revision.is_none() && flyout.is_opening_or_visible(&window)? =>
        {
            flyout.request_dismiss(&window).await
        }
        _ => show_flyout(&app, &mut flyout, Opening::Live),
    }
}

#[tauri::command]
pub async fn get_shortcut(app: AppHandle) -> (String, bool, bool) {
    let state = app.state::<Mutex<Flyout>>();
    let flyout = state.lock().await;
    let (keys, enabled) = flyout.settings.shortcut();
    (
        keys.to_owned(),
        enabled,
        crate::shortcuts::active(&app, keys).is_some(),
    )
}

#[tauri::command]
pub async fn set_shortcut(app: AppHandle, keys: String, enabled: bool) -> Result<(), String> {
    let state = app.state::<Mutex<Flyout>>();
    let mut flyout = state.lock().await;
    crate::shortcuts::change(&app, &mut flyout.settings, &keys, enabled)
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

    let settings = WebviewWindowBuilder::from_config(app, config)
        .map_err(|e| e.to_string())?
        .on_new_window(|url, _| {
            // Open trusted links in the browser. Never create a second webview.
            if url.scheme() == "https"
                && matches!(
                    url.host_str(),
                    Some("github.com" | "www.linkedin.com" | "buymeacoffee.com" | "buymeatea.in")
                )
                && let Err(error) = open::that_detached(url.as_str())
            {
                eprintln!("Could not open project link: {error}");
            }
            tauri::webview::NewWindowResponse::Deny
        })
        .build()
        .map_err(|e| e.to_string())?;

    #[cfg(windows)]
    crate::copilot::register(&settings);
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
