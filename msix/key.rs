// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

#![windows_subsystem = "windows"]

use std::{env, io, process::Command};

// Keep the previous powerflyout://flyout/ link working across Store upgrades.
// Never pass caller-provided arguments through to the resident process.
fn opens_menu(request: Option<&str>) -> bool {
    let Some(uri) = request else {
        return true; // Direct execution of the key helper.
    };
    let uri = uri.trim_end_matches('/');
    [
        "powerflyout://flyout",
        "powerflyout://?state=Tap",
        "powerflyout://?state=Down",
        "powerflyout:///?state=Tap",
        "powerflyout:///?state=Down",
    ]
    .iter()
    .any(|known| uri.eq_ignore_ascii_case(known))
}

fn main() -> io::Result<()> {
    let request = env::args().nth(1);
    if opens_menu(request.as_deref()) {
        let app = env::current_exe()?.with_file_name("PowerFlyOut.exe");
        Command::new(app).arg("powerflyout://flyout/").spawn()?;
    }
    Ok(())
}

#[test]
fn key_never_opens_settings_or_reacts_to_release() {
    assert!(opens_menu(None));
    for uri in [
        "powerflyout://flyout/",
        "powerflyout://?state=Tap",
        "powerflyout://?state=Down",
    ] {
        assert!(opens_menu(Some(uri)));
    }
    for uri in [
        "powerflyout://release/",
        "powerflyout://?state=Up",
        "--settings",
        "powerflyout://settings",
    ] {
        assert!(!opens_menu(Some(uri)));
    }
}
