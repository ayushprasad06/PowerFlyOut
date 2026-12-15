// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use crate::{LaunchWindow, launch_window};
use tauri::{AppHandle, Manager, WebviewWindow};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, PROPERTYKEY, WPARAM},
        System::{Com::StructuredStorage::PROPVARIANT, Variant::VT_UINT},
        UI::{
            Shell::{
                DefSubclassProc,
                PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow},
                RemoveWindowSubclass, SetWindowSubclass,
            },
            WindowsAndMessaging::{WM_APP, WM_NCDESTROY},
        },
    },
    core::GUID,
};

// https://learn.microsoft.com/windows/apps/develop/windows-integration/copilot-key-state
const MESSAGE: u32 = WM_APP + 0x504;
const FAST_PATH: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x38652bca_4329_4e74_86f9_39cf29345eea),
    pid: 2,
};

// Windows can deliver a key press directly to the running Settings window.
// Keep the URI declarations for cold starts and systems without fast activation.
pub fn register(settings: &WebviewWindow) {
    let window = settings.clone();
    if let Err(error) = settings.run_on_main_thread(move || {
        if let Ok(hwnd) = window.hwnd()
            && let Err(error) = install(hwnd, window.app_handle())
        {
            eprintln!("Copilot fast activation unavailable: {error}");
        }
    }) {
        eprintln!("Could not schedule Copilot registration: {error}");
    }
}

fn install(hwnd: HWND, app: &AppHandle) -> windows::core::Result<()> {
    // The subclass and property must be installed on the HWND's owning thread.
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd)?;
        let mut value = PROPVARIANT::default();
        let fields = &mut *value.Anonymous.Anonymous;
        fields.vt = VT_UINT;
        fields.Anonymous.uintVal = MESSAGE;
        let app = Box::into_raw(Box::new(app.clone()));
        if !SetWindowSubclass(hwnd, Some(on_message), MESSAGE as usize, app as usize).as_bool() {
            drop(Box::from_raw(app));
            return Err(windows::core::Error::from_thread());
        }
        // From here the subclass owns the handle until WM_NCDESTROY.
        store.SetValue(&FAST_PATH, &value)?;
        store.Commit()
    }
}

unsafe extern "system" fn on_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    // MessageWParam in AppxManifest.xml: tap and hold-start open, release does nothing.
    if message == MESSAGE {
        if matches!(wparam.0, 0 | 1) {
            let app = unsafe { &*(data as *const AppHandle) };
            launch_window(app, LaunchWindow::Flyout);
        }
        return LRESULT(0);
    }
    unsafe {
        if message == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(hwnd, Some(on_message), id);
            drop(Box::from_raw(data as *mut AppHandle));
        }
        DefSubclassProc(hwnd, message, wparam, lparam)
    }
}
