use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    App,
};

use crate::windows;

pub fn setup_tray(app: &App) -> tauri::Result<()> {
    let settings = MenuItem::with_id(
        app, "settings", "Open Settings", true, None::<&str>
    )?;

    let flyout = MenuItem::with_id(
        app, "flyout", "Show Power Menu", true, None::<&str>
    )?;

    let quit = MenuItem::with_id(
        app, "quit", "Quit PowerFlyOut", true, None::<&str>
    )?;

    let menu = Menu::with_items(
        app,
        &[&settings, &flyout, &quit]
    )?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("PowerFlyOut")
        .menu(&menu)
        .on_menu_event(|app, event| {
            match event.id.as_ref() {
                "settings" => {
                    let app = app.clone();

                    tauri::async_runtime::spawn(async move {
                        if let Err(error) = windows::open_settings(&app) {
                            eprintln!("{error}");
                        }
                    });
                }

                "flyout" => {
                    let app = app.clone();

                    tauri::async_runtime::spawn(async move {
                        if let Err(error) = windows::open_flyout(app).await {
                            eprintln!("{error}");
                        }
                    });
                }

                "quit" => {
                    app.exit(0);
                }

                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}