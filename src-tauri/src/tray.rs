// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use tauri::{
    App,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

use crate::{LaunchWindow, launch_window};

pub fn setup_tray(app: &App) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Open Settings", true, None::<&str>)?;

    let flyout = MenuItem::with_id(app, "flyout", "Show Power Menu", true, None::<&str>)?;

    let quit = MenuItem::with_id(app, "quit", "Quit PowerFlyOut", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&settings, &flyout, &quit])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("PowerFlyOut")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "settings" => launch_window(app, LaunchWindow::Settings),
            "flyout" => launch_window(app, LaunchWindow::Flyout),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    Ok(())
}
