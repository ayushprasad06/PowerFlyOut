mod settings;
mod shortcuts;
mod tray;
mod windows;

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
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            route_launch(app, args);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let settings = settings::load_settings(app.handle()).unwrap_or_else(|error| {
                eprintln!("Failed to load settings: {error}");
                settings::Settings::default()
            });

            windows::setup_flyout(app.handle(), settings.extra_responsiveness);

            tray::setup_tray(app)?;
            shortcuts::setup_shortcuts(app.handle());
            route_launch(app.handle(), std::env::args().collect());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            windows::open_flyout,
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
            tauri::RunEvent::ExitRequested {
                api, code: None, ..
            } => api.prevent_exit(),
            _ => {}
        });
}
