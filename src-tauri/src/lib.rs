// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

mod actions;
mod appearance;
#[cfg(windows)]
mod copilot;
mod settings;
mod shortcuts;
mod startup;
mod tray;
mod windows;
mod windows_shortcut;

#[derive(Clone, Copy, Debug, PartialEq)]
enum LaunchWindow {
    Settings,
    Flyout,
}

fn launch_window(app: &tauri::AppHandle, target: LaunchWindow) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = match target {
            LaunchWindow::Settings => windows::open_settings(&app),
            LaunchWindow::Flyout => windows::open_flyout(app).await,
        };
        if let Err(error) = result {
            eprintln!("{error}");
        }
    });
}

fn launch_target(args: &[String], packaged: bool) -> Option<LaunchWindow> {
    // Copilot sends a second URI on key release. Opening again would steal focus.
    if args.iter().any(|arg| {
        arg == "--startup"
            || arg
                .trim_end_matches('/')
                .eq_ignore_ascii_case("powerflyout://release")
    }) {
        return None;
    }
    // The key helper always sends an explicit flyout request.
    if args.iter().any(|arg| {
        arg.trim_end_matches('/')
            .eq_ignore_ascii_case("powerflyout://flyout")
    }) {
        return Some(LaunchWindow::Flyout);
    }
    // PowerFlyOut.exe is the product entry in MSIX. The portable build
    // keeps its existing no-argument power menu behavior.
    if packaged || args.iter().any(|arg| arg == "--settings") {
        Some(LaunchWindow::Settings)
    } else {
        Some(LaunchWindow::Flyout)
    }
}

fn route_launch(app: &tauri::AppHandle, args: Vec<String>) {
    if let Some(target) = launch_target(&args, startup::packaged().unwrap_or(false)) {
        launch_window(app, target);
    }
}

#[test]
fn initial_and_forwarded_activations_share_routing() {
    use LaunchWindow::{Flyout, Settings};
    assert_eq!(
        launch_target(&["--settings".into(), "powerflyout://flyout/".into()], true),
        Some(Flyout)
    );
    for (argument, expected) in [
        ("", Some(Flyout)),
        ("--settings", Some(Settings)),
        ("--startup", None),
        ("powerflyout://flyout/", Some(Flyout)),
        ("powerflyout://release/", None),
        ("PowerFlyOut://Release", None),
    ] {
        let mut args = vec!["powerflyout.exe".to_string()];
        if !argument.is_empty() {
            args.push(argument.to_string());
        }
        for request in [args.as_slice(), &args[1..]] {
            assert_eq!(launch_target(request, false), expected);
            let msix = if argument.is_empty() {
                Some(Settings)
            } else {
                expected
            };
            assert_eq!(launch_target(request, true), msix);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            route_launch(app, args);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let settings = settings::Settings::load(app.handle())?;
            shortcuts::setup_shortcuts(app.handle(), &settings);
            windows::setup_flyout(app.handle(), settings);
            tray::setup_tray(app)?;
            route_launch(app.handle(), std::env::args().collect());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            shortcuts::record_shortcut,
            windows_shortcut::windows_shortcut_status,
            windows_shortcut::open_keyboard_settings,
            windows::get_shortcut,
            windows::set_shortcut,
            startup::get_startup,
            startup::set_startup,
            windows::preview_flyout,
            windows::flyout_ready,
            windows::activate_action,
            windows::get_menu_settings,
            windows::set_menu_settings,
            windows::get_extra_responsiveness,
            windows::set_extra_responsiveness
        ])
        .build(tauri::generate_context!())
        .expect("Error while building PowerFlyOut")
        .run(|app, event| match event {
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::Destroyed,
                ..
            } if label == "flyout" => windows::flyout_destroyed(app),
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::Destroyed,
                ..
            } if label == "main" => shortcuts::record_shortcut(false),
            tauri::RunEvent::ExitRequested {
                api, code: None, ..
            } => api.prevent_exit(),
            _ => {}
        });
}
